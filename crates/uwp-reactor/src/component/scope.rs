use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use super::effects::{EffectSlot, cleanup_effects};
use super::tasks::TaskGroup;
use super::{Component, ComponentContext, ContextEnvironment, MessageDispatcher, ViewContext};
use crate::declaration::{Key, View};

pub(crate) struct ScopeRegistry {
    components: HashMap<Vec<Key>, Box<dyn ErasedComponent>>,
    seen: HashSet<Vec<Key>>,
}

impl ScopeRegistry {
    pub(crate) fn new() -> Self {
        Self {
            components: HashMap::new(),
            seen: HashSet::new(),
        }
    }

    pub(crate) fn begin_render(&mut self) {
        self.seen.clear();
    }

    pub(crate) fn retain_seen(&mut self) {
        self.components.retain(|path, _| self.seen.contains(path));
    }

    pub(crate) fn mark_seen(&mut self, path: Vec<Key>) {
        self.seen.insert(path);
    }

    pub(crate) fn entry(
        &mut self,
        path: Vec<Key>,
    ) -> std::collections::hash_map::Entry<'_, Vec<Key>, Box<dyn ErasedComponent>> {
        self.components.entry(path)
    }

    pub(crate) fn get_mut(&mut self, path: &[Key]) -> Option<&mut Box<dyn ErasedComponent>> {
        self.components.get_mut(path)
    }
}

pub(crate) trait ErasedFactory: Send + Sync {
    fn component_type(&self) -> TypeId;
    fn input(&self) -> Box<dyn Any + Send>;
    fn create(&self, path: Vec<Key>, dispatcher: MessageDispatcher) -> Box<dyn ErasedComponent>;
}

pub(crate) trait ErasedComponent: Send {
    fn component_type(&self) -> TypeId;
    fn input_matches(&self, input: &dyn Any) -> bool;
    fn input_changed(&mut self, input: &dyn Any);
    fn update(&mut self, message: Box<dyn Any + Send>);
    fn view(
        &self,
        path: Vec<Key>,
        dispatcher: MessageDispatcher,
        contexts: &ContextEnvironment,
    ) -> View;
}

pub(crate) struct TypedFactory<C: Component> {
    pub(crate) input: Mutex<C::Input>,
}

impl<C: Component> ErasedFactory for TypedFactory<C> {
    fn component_type(&self) -> TypeId {
        TypeId::of::<C>()
    }

    fn input(&self) -> Box<dyn Any + Send> {
        Box::new(
            self.input
                .lock()
                .expect("component factory input mutex poisoned")
                .clone(),
        )
    }

    fn create(&self, path: Vec<Key>, dispatcher: MessageDispatcher) -> Box<dyn ErasedComponent> {
        let input = self
            .input
            .lock()
            .expect("component factory input mutex poisoned")
            .clone();
        let send = message_sender::<C>(path.clone(), Arc::clone(&dispatcher));
        let tasks = TaskGroup::default();
        let context = ComponentContext::with_sender_and_tasks(input.clone(), send, tasks.clone());
        Box::new(TypedScope {
            component: C::create(&input, &context),
            input,
            path,
            dispatcher,
            tasks,
            effects: Mutex::new(Vec::new()),
        })
    }
}

pub(crate) struct TypedScope<C: Component> {
    component: C,
    input: C::Input,
    path: Vec<Key>,
    dispatcher: MessageDispatcher,
    tasks: TaskGroup,
    effects: Mutex<Vec<EffectSlot>>,
}

impl<C: Component> ErasedComponent for TypedScope<C> {
    fn component_type(&self) -> TypeId {
        TypeId::of::<C>()
    }

    fn input_matches(&self, input: &dyn Any) -> bool {
        input
            .downcast_ref::<C::Input>()
            .is_some_and(|input| self.input == *input)
    }

    fn input_changed(&mut self, input: &dyn Any) {
        let input = input
            .downcast_ref::<C::Input>()
            .expect("component input type changed");
        self.input = input.clone();
        let context = ComponentContext::with_sender_and_tasks(
            self.input.clone(),
            message_sender::<C>(self.path.clone(), Arc::clone(&self.dispatcher)),
            self.tasks.clone(),
        );
        self.component.input_changed(input, &context);
    }

    fn update(&mut self, message: Box<dyn Any + Send>) {
        let message = message
            .downcast::<C::Message>()
            .unwrap_or_else(|_| panic!("component message type changed"));
        let context = ComponentContext::with_sender_and_tasks(
            self.input.clone(),
            message_sender::<C>(self.path.clone(), Arc::clone(&self.dispatcher)),
            self.tasks.clone(),
        );
        self.component.update(*message, &context);
    }

    fn view(
        &self,
        path: Vec<Key>,
        dispatcher: MessageDispatcher,
        contexts: &ContextEnvironment,
    ) -> View {
        let send = message_sender::<C>(path, dispatcher);
        let mut context = ViewContext::with_contexts(send, contexts.clone());
        let view = self.component.view(&self.input, &mut context);
        context
            .effects
            .commit(&mut self.effects.lock().expect("effect mutex poisoned"));
        view
    }
}

impl<C: Component> Drop for TypedScope<C> {
    fn drop(&mut self) {
        self.tasks.cancel_all();
        cleanup_effects(&mut self.effects.lock().expect("effect mutex poisoned"));
    }
}

fn message_sender<C: Component>(
    path: Vec<Key>,
    dispatcher: MessageDispatcher,
) -> Arc<dyn Fn(C::Message) -> bool + Send + Sync> {
    Arc::new(move |message| dispatcher(path.clone(), Box::new(message)))
}
