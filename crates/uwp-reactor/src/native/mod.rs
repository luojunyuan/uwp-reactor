use std::any::Any;

use std::sync::{Arc, Mutex, Weak};

use crate::component::effects::{EffectSlot, cleanup_effects};
use crate::component::scope::ScopeRegistry;
use crate::component::{
    Component, ComponentContext, ContextEnvironment, MessageDispatcher, MessageQueue,
    PendingMessage, SharedQueue, TaskGroup, ViewContext,
};
use crate::declaration::{Key, Node, View};
use crate::ir::MountedNode;
use crate::window::WindowHandle;
use crate::{Error, Result};

pub struct ApplicationRuntime;

pub(crate) mod app;
pub(crate) mod message_queue;

pub(crate) struct Runtime<C: Component> {
    pub(crate) input: C::Input,
    pub(crate) component: C,
    pub(crate) window: WindowHandle,
    pub(crate) root: Option<MountedNode>,
    pub(crate) message_queue: SharedQueue,
    scopes: ScopeRegistry,
    root_tasks: TaskGroup,
    root_effects: Vec<EffectSlot>,
}

impl<C: Component> Runtime<C> {
    fn new(
        input: C::Input,
        component: C,
        window: WindowHandle,
        message_queue: SharedQueue,
        root_tasks: TaskGroup,
    ) -> Self {
        Self {
            input,
            component,
            window,
            root: None,
            message_queue,
            scopes: ScopeRegistry::new(),
            root_tasks,
            root_effects: Vec::new(),
        }
    }

    pub(crate) fn view(&mut self, dispatcher: MessageDispatcher) -> View {
        self.scopes.begin_render();
        let contexts = ContextEnvironment::default();
        let root_send = {
            let dispatcher = Arc::clone(&dispatcher);
            Arc::new(move |message: C::Message| dispatcher(Vec::new(), Box::new(message)))
        };
        let mut context = ViewContext::with_contexts(root_send, contexts.clone());
        let view = self.component.view(&self.input, &mut context);
        context.commit_effects(&mut self.root_effects);
        let view = self.expand_node(view.0, Vec::new(), 0, None, &dispatcher, &contexts);
        self.scopes.retain_seen();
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
                self.scopes.mark_seen(component_path.clone());
                let instance = self
                    .scopes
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

fn enqueue_message(queue: &SharedQueue, path: Vec<Key>, message: Box<dyn Any + Send>) -> bool {
    let Some(wake) = message_queue::enqueue(queue, path, message) else {
        return false;
    };
    if wake {
        let waker = queue
            .lock()
            .expect("component message queue mutex poisoned")
            .waker
            .clone();
        if let Some(waker) = waker {
            waker();
        }
    }
    true
}

pub(crate) fn message_dispatcher<C: Component>(
    runtime: &Arc<Mutex<Runtime<C>>>,
) -> MessageDispatcher {
    let weak = Arc::downgrade(runtime);
    let (queue, window) = {
        let runtime = runtime.lock().expect("runtime mutex poisoned");
        (runtime.message_queue.clone(), runtime.window.clone())
    };
    message_dispatcher_from_parts(weak, queue, window)
}

fn message_dispatcher_from_parts<C: Component>(
    weak: Weak<Mutex<Runtime<C>>>,
    queue: SharedQueue,
    window: WindowHandle,
) -> MessageDispatcher {
    Arc::new(move |path, message| {
        let accepted = enqueue_message(&queue, path, message);
        if accepted {
            schedule_drain(&weak, &queue, &window);
        }
        accepted
    })
}

fn schedule_drain<C: Component>(
    weak: &Weak<Mutex<Runtime<C>>>,
    queue: &SharedQueue,
    window: &WindowHandle,
) {
    let weak = weak.clone();
    let queue = queue.clone();
    if let Err(error) = window.dispatch(move || drain_messages(&weak, &queue)) {
        eprintln!("uwp-reactor dispatcher failed: {error}");
    }
}

pub(crate) fn drain_messages<C: Component>(weak: &Weak<Mutex<Runtime<C>>>, queue: &SharedQueue) {
    let Some(runtime) = weak.upgrade() else {
        return;
    };
    loop {
        let Some(PendingMessage {
            path,
            message,
            sequence,
        }) = queue
            .lock()
            .expect("component message queue mutex poisoned")
            .pop_front()
        else {
            return;
        };
        let Ok(mut state) = runtime.try_lock() else {
            message_queue::restore_front(
                queue,
                PendingMessage {
                    path,
                    message,
                    sequence,
                },
            );
            return;
        };
        let dispatcher =
            message_dispatcher_from_parts(weak.clone(), queue.clone(), state.window.clone());
        if path.is_empty() {
            let message = message
                .downcast::<C::Message>()
                .unwrap_or_else(|_| panic!("root component message type changed"));
            let input = state.input.clone();
            let sender = {
                let dispatcher = Arc::clone(&dispatcher);
                Arc::new(move |message: C::Message| dispatcher(Vec::new(), Box::new(message)))
            };
            let root_tasks = state.root_tasks.clone();
            state.component.update(
                *message,
                &ComponentContext::with_sender_and_tasks(input, sender, root_tasks),
            );
        } else if let Some(component) = state.scopes.get_mut(&path) {
            component.update(message);
        }
        drop(state);
        if let Err(error) = crate::reconcile::render(&runtime) {
            eprintln!("uwp-reactor render failed: {error}");
            return;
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

impl ApplicationRuntime {
    pub(crate) fn run_component<C: Component>(input: C::Input) -> Result<()> {
        crate::app::start::<C>(input)
    }

    pub(crate) fn launch<C: Component>(input: C::Input) -> Result<Arc<Mutex<Runtime<C>>>> {
        let window = WindowHandle::current()?;
        let message_queue = Arc::new(Mutex::new(MessageQueue::default()));
        let target = Arc::new(Mutex::new(None::<Weak<Mutex<Runtime<C>>>>));
        let target_for_sender = Arc::clone(&target);
        let queue_for_sender = Arc::clone(&message_queue);
        let window_for_sender = window.clone();
        let root_tasks = TaskGroup::default();
        let sender = Arc::new(move |message: C::Message| {
            if !enqueue_message(&queue_for_sender, Vec::new(), Box::new(message)) {
                return false;
            }
            if let Some(weak) = target_for_sender
                .lock()
                .expect("root component target mutex poisoned")
                .clone()
            {
                schedule_drain(&weak, &queue_for_sender, &window_for_sender);
            }
            true
        });
        let component = C::create(
            &input,
            &ComponentContext::with_sender_and_tasks(input.clone(), sender, root_tasks.clone()),
        );
        let runtime = Arc::new(Mutex::new(Runtime::new(
            input,
            component,
            window.clone(),
            message_queue,
            root_tasks,
        )));
        *target.lock().expect("root component target mutex poisoned") =
            Some(Arc::downgrade(&runtime));
        crate::reconcile::render(&runtime)?;
        window.activate()?;
        Ok(runtime)
    }
}

impl<C: Component> Drop for Runtime<C> {
    fn drop(&mut self) {
        self.root_tasks.cancel_all();
        cleanup_effects(&mut self.root_effects);
        self.message_queue
            .lock()
            .expect("component message queue mutex poisoned")
            .close();
    }
}

pub(crate) fn startup_error() -> Error {
    Error::new(
        windows_core::HRESULT(0x80004005u32 as i32),
        "UWP application startup callback was not installed",
    )
}
