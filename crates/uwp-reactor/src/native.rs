use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, Weak};

use crate::component::{
    Component, ComponentContext, ContextEnvironment, ErasedComponent, MessageDispatcher,
    ViewContext,
};
use crate::declaration::{Key, Node, View};
use crate::ir::MountedNode;
use crate::window::WindowHandle;
use crate::{Error, Result};

pub struct ApplicationRuntime;

pub(crate) struct Runtime<C: Component> {
    pub(crate) input: C::Input,
    pub(crate) component: C,
    pub(crate) window: WindowHandle,
    pub(crate) root: Option<MountedNode>,
    components: HashMap<Vec<Key>, Box<dyn ErasedComponent>>,
    seen_components: HashSet<Vec<Key>>,
}

impl<C: Component> Runtime<C> {
    fn new(input: C::Input, component: C, window: WindowHandle) -> Self {
        Self {
            input,
            component,
            window,
            root: None,
            components: HashMap::new(),
            seen_components: HashSet::new(),
        }
    }

    pub(crate) fn view(&mut self, dispatcher: MessageDispatcher) -> View {
        self.seen_components.clear();
        let contexts = ContextEnvironment::default();
        let root_send = {
            let dispatcher = Arc::clone(&dispatcher);
            Arc::new(move |message: C::Message| {
                dispatcher(Vec::new(), Box::new(message));
            })
        };
        let mut context = ViewContext::with_contexts(root_send, contexts.clone());
        let view = self.component.view(&self.input, &mut context);
        let view = self.expand_node(view.0, Vec::new(), 0, None, &dispatcher, &contexts);
        self.components
            .retain(|path, _| self.seen_components.contains(path));
        View(view)
    }

    fn expand_node(
        &mut self,
        node: Node,
        path: Vec<Key>,
        position: usize,
        key_override: Option<Key>,
        dispatcher: &MessageDispatcher,
        contexts: &ContextEnvironment,
    ) -> Node {
        match node {
            Node::Keyed { key, node } => {
                let node = self.expand_node(
                    *node,
                    path,
                    position,
                    Some(key.clone()),
                    dispatcher,
                    contexts,
                );
                Node::Keyed {
                    key,
                    node: Box::new(node),
                }
            }
            Node::Component(component) => {
                let key = key_override.unwrap_or_else(|| positional_key(&path, position));
                let mut component_path = path;
                component_path.push(key.clone());
                self.seen_components.insert(component_path.clone());
                let instance = self
                    .components
                    .entry(component_path.clone())
                    .or_insert_with(|| {
                        component
                            .factory
                            .create(component_path.clone(), Arc::clone(dispatcher))
                    });
                assert_eq!(
                    instance.component_type(),
                    component.factory.component_type(),
                    "component {key} changed type"
                );
                let input = component.factory.input();
                if !instance.input_matches(input.as_ref()) {
                    instance.input_changed(input.as_ref());
                }
                let view = instance.view(component_path.clone(), Arc::clone(dispatcher), contexts);
                let view = self.expand_node(view.0, component_path, 0, None, dispatcher, contexts);
                Node::Keyed {
                    key,
                    node: Box::new(view),
                }
            }
            Node::StackPanel {
                orientation,
                spacing,
                children,
            } => Node::StackPanel {
                orientation,
                spacing,
                children: children
                    .into_iter()
                    .enumerate()
                    .map(|(index, child)| {
                        View(self.expand_node(
                            child.0,
                            path.clone(),
                            index,
                            None,
                            dispatcher,
                            contexts,
                        ))
                    })
                    .collect(),
            },
            Node::Provider { id, value, child } => {
                let contexts = contexts.with_arc(id, value);
                self.expand_node(*child, path, position, key_override, dispatcher, &contexts)
            }
            node => node,
        }
    }
}

fn positional_key(path: &[Key], position: usize) -> Key {
    let mut value = String::from("__component");
    for key in path {
        value.push(':');
        value.push_str(key.as_str());
    }
    value.push(':');
    value.push_str(&position.to_string());
    value.into()
}

pub(crate) fn dispatch_path<C: Component>(
    runtime: &Weak<Mutex<Runtime<C>>>,
    path: Vec<Key>,
    message: Box<dyn Any + Send>,
) {
    let Some(runtime) = runtime.upgrade() else {
        return;
    };
    {
        let mut runtime = runtime.lock().expect("runtime mutex poisoned");
        if path.is_empty() {
            let message = message
                .downcast::<C::Message>()
                .unwrap_or_else(|_| panic!("root component message type changed"));
            let input = runtime.input.clone();
            runtime
                .component
                .update(*message, &ComponentContext::new(input));
        } else if let Some(component) = runtime.components.get_mut(&path) {
            component.update(message);
        } else {
            return;
        }
    }
    if let Err(error) = crate::reconcile::render(&runtime) {
        eprintln!("uwp-reactor render failed: {error}");
    }
}

impl ApplicationRuntime {
    pub(crate) fn run_component<C: Component>(input: C::Input) -> Result<()> {
        crate::app::start::<C>(input)
    }

    pub(crate) fn launch<C: Component>(input: C::Input) -> Result<Arc<Mutex<Runtime<C>>>> {
        let target = Arc::new(Mutex::new(None::<Weak<Mutex<Runtime<C>>>>));
        let target_for_sender = Arc::clone(&target);
        let sender = Arc::new(move |message: C::Message| {
            let target = target_for_sender
                .lock()
                .expect("root component sender mutex poisoned")
                .clone();
            if let Some(target) = target {
                dispatch_path(&target, Vec::new(), Box::new(message));
            }
        });
        let component = C::create(
            &input,
            &ComponentContext::with_sender(input.clone(), sender),
        );
        let window = WindowHandle::current()?;
        let runtime = Arc::new(Mutex::new(Runtime::new(input, component, window.clone())));
        *target.lock().expect("root component sender mutex poisoned") =
            Some(Arc::downgrade(&runtime));
        crate::reconcile::render(&runtime)?;
        window.activate()?;
        Ok(runtime)
    }
}

pub(crate) fn startup_error() -> Error {
    Error::new(
        windows_core::HRESULT(0x80004005u32 as i32),
        "UWP application startup callback was not installed",
    )
}
