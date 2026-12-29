use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::declaration::{Key, KeyedView, Node, View, keyed};

/// A callback that can be attached to a UWP event.
///
/// Reactor keeps callbacks reference counted so a declaration can be cloned while it is being
/// reconciled. The UWP projection invokes callbacks through the Windows delegate ABI, so the
/// callback and its payload remain thread safe even though all UI work is performed on the Xaml
/// thread.
pub struct Callback<T> {
    handler: Arc<dyn Fn(T) + Send + Sync>,
}

impl<T> Clone for Callback<T> {
    fn clone(&self) -> Self {
        Self {
            handler: Arc::clone(&self.handler),
        }
    }
}

impl<T: Send + 'static> Callback<T> {
    pub(crate) fn new(handler: impl Fn(T) + Send + Sync + 'static) -> Self {
        Self {
            handler: Arc::new(handler),
        }
    }

    pub(crate) fn invoke(&self, value: T) {
        (self.handler)(value);
    }
}

/// Context passed to component lifecycle methods.
pub struct ComponentContext<C: Component> {
    input: C::Input,
    send: Arc<dyn Fn(C::Message) + Send + Sync>,
}

impl<C: Component> ComponentContext<C> {
    pub(crate) fn with_sender(
        input: C::Input,
        send: Arc<dyn Fn(C::Message) + Send + Sync>,
    ) -> Self {
        Self { input, send }
    }

    /// Returns the input currently applied to the component.
    pub fn input(&self) -> &C::Input {
        &self.input
    }

    pub fn sender(&self) -> ComponentSender<C::Message> {
        ComponentSender {
            send: Arc::clone(&self.send),
        }
    }

    pub fn callback<T: Send + 'static>(
        &self,
        map: impl Fn(T) -> C::Message + Send + Sync + 'static,
    ) -> Callback<T> {
        let send = Arc::clone(&self.send);
        Callback::new(move |value| send(map(value)))
    }

    pub fn forward(&self) -> Callback<C::Message> {
        let send = Arc::clone(&self.send);
        Callback::new(move |message| send(message))
    }

    pub fn message(&self, message: C::Message) -> Callback<()>
    where
        C::Message: Clone + Send + Sync + 'static,
    {
        let send = Arc::clone(&self.send);
        Callback::new(move |()| send(message.clone()))
    }

    pub fn spawn_background(
        &self,
        work: impl FnOnce() -> C::Message + Send + 'static,
    ) -> std::thread::JoinHandle<()>
    where
        C::Message: Send,
    {
        let sender = self.sender();
        std::thread::spawn(move || {
            let _ = sender.send(work());
        })
    }
}

pub struct ViewContext<C: Component> {
    send: Arc<dyn Fn(C::Message) + Send + Sync>,
    contexts: ContextEnvironment,
}

impl<C: Component> ViewContext<C> {
    pub(crate) fn with_contexts(
        send: Arc<dyn Fn(C::Message) + Send + Sync>,
        contexts: ContextEnvironment,
    ) -> Self {
        Self { send, contexts }
    }

    pub fn sender(&self) -> ComponentSender<C::Message> {
        ComponentSender {
            send: Arc::clone(&self.send),
        }
    }

    pub fn callback<T: Send + 'static>(
        &self,
        map: impl Fn(T) -> C::Message + Send + Sync + 'static,
    ) -> Callback<T> {
        let send = Arc::clone(&self.send);
        Callback::new(move |value| send(map(value)))
    }

    pub fn forward(&self) -> Callback<C::Message> {
        let send = Arc::clone(&self.send);
        Callback::new(move |message| send(message))
    }

    pub fn message(&self, message: C::Message) -> Callback<()>
    where
        C::Message: Clone + Send + Sync + 'static,
    {
        let send = Arc::clone(&self.send);
        Callback::new(move |()| send(message.clone()))
    }

    /// Reads a value from the nearest provider, or returns the context default.
    pub fn use_context<T: Clone + Send + Sync + 'static>(&self, context: &Context<T>) -> T {
        self.contexts
            .get(context.id)
            .and_then(|value| value.downcast_ref::<T>())
            .cloned()
            .unwrap_or_else(|| context.default.clone())
    }

    pub fn window_frame(&mut self, title: impl Into<String>, content: impl Into<View>) -> View {
        use crate::controls::{Orientation, StackPanel, TextBlock};

        StackPanel::new()
            .orientation(Orientation::Vertical)
            .spacing(16.0)
            .children([
                TextBlock::new().text(title.into()).font_size(28.0).into(),
                content.into(),
            ])
            .into()
    }
}

static NEXT_CONTEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A typed value that can be provided to descendant components during a render.
#[derive(Clone)]
pub struct Context<T> {
    id: u64,
    default: T,
}

impl<T: Clone + Send + Sync + 'static> Context<T> {
    pub fn new(default: T) -> Self {
        Self {
            id: NEXT_CONTEXT_ID.fetch_add(1, Ordering::Relaxed),
            default,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct ContextEnvironment {
    values: Arc<HashMap<u64, Arc<dyn Any + Send + Sync>>>,
}

impl ContextEnvironment {
    pub(crate) fn with_arc(&self, id: u64, value: Arc<dyn Any + Send + Sync>) -> Self {
        let mut values = (*self.values).clone();
        values.insert(id, value);
        Self {
            values: Arc::new(values),
        }
    }

    fn get(&self, id: u64) -> Option<&(dyn Any + Send + Sync)> {
        self.values.get(&id).map(Arc::as_ref)
    }
}

/// Provides a typed value to all descendant component views.
pub fn provide<T: Clone + Send + Sync + 'static>(
    context: &Context<T>,
    value: T,
    child: impl Into<View>,
) -> View {
    View(Node::Provider {
        id: context.id,
        value: Arc::new(value),
        child: Box::new(child.into().0),
    })
}

/// A typed message sender retained by component code.
pub struct ComponentSender<M> {
    send: Arc<dyn Fn(M) + Send + Sync>,
}

impl<M> Clone for ComponentSender<M> {
    fn clone(&self) -> Self {
        Self {
            send: Arc::clone(&self.send),
        }
    }
}

impl<M: 'static> ComponentSender<M> {
    #[must_use]
    pub fn send(&self, message: M) -> bool {
        (self.send)(message);
        true
    }

    pub fn callback<T: Send + 'static>(
        &self,
        map: impl Fn(T) -> M + Send + Sync + 'static,
    ) -> Callback<T>
    where
        M: Send,
    {
        let send = self.clone();
        Callback::new(move |value| {
            let _ = send.send(map(value));
        })
    }

    pub fn forward(&self) -> Callback<M>
    where
        M: Send,
    {
        self.callback(std::convert::identity)
    }

    pub fn message(&self, message: M) -> Callback<()>
    where
        M: Clone + Send + Sync,
    {
        let send = self.clone();
        Callback::new(move |()| {
            let _ = send.send(message.clone());
        })
    }
}

/// A component owns state and returns a declarative view from that state.
///
/// `input_changed` is called when a retained component receives a new input without recreating
/// the component. The additional bounds keep callback storage compatible with the UWP delegate ABI.
pub trait Component: Sized + Send + 'static {
    type Input: Clone + PartialEq + Send + 'static;
    type Message: Send + Sync + 'static;

    fn create(input: &Self::Input, context: &ComponentContext<Self>) -> Self;

    fn input_changed(&mut self, _input: &Self::Input, _context: &ComponentContext<Self>) {}

    fn update(&mut self, _message: Self::Message, _context: &ComponentContext<Self>) {}

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View;
}

/// A component declaration that can be embedded in another component view.
#[derive(Clone)]
pub struct ComponentNode {
    pub(crate) key: Option<Key>,
    pub(crate) factory: Arc<dyn ErasedFactory>,
}

pub fn component<C: Component>(key: impl Into<Key>, input: C::Input) -> ComponentNode {
    ComponentNode {
        key: Some(key.into()),
        factory: Arc::new(TypedFactory::<C> {
            input: Mutex::new(input),
        }),
    }
}

impl View {
    /// Embeds a component with an automatically generated positional key.
    pub fn component<C: Component>(input: C::Input) -> Self {
        ComponentNode {
            key: None,
            factory: Arc::new(TypedFactory::<C> {
                input: Mutex::new(input),
            }),
        }
        .into()
    }
}

impl ComponentNode {
    /// Gives an explicitly keyed component a key suitable for a keyed collection.
    pub fn keyed(self) -> KeyedView {
        let key = self
            .key
            .clone()
            .expect("only explicitly keyed components can be converted directly to KeyedView");
        keyed(key, self)
    }
}

pub(crate) type MessageDispatcher =
    Arc<dyn Fn(Vec<Key>, Box<dyn Any + Send>) + Send + Sync + 'static>;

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

struct TypedFactory<C: Component> {
    input: Mutex<C::Input>,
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
        let context = ComponentContext::with_sender(input.clone(), send);
        Box::new(TypedComponent {
            component: C::create(&input, &context),
            input,
            path,
            dispatcher,
        })
    }
}

struct TypedComponent<C: Component> {
    component: C,
    input: C::Input,
    path: Vec<Key>,
    dispatcher: MessageDispatcher,
}

impl<C: Component> ErasedComponent for TypedComponent<C> {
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
        let context = ComponentContext::with_sender(
            self.input.clone(),
            message_sender::<C>(self.path.clone(), Arc::clone(&self.dispatcher)),
        );
        self.component.input_changed(input, &context);
    }

    fn update(&mut self, message: Box<dyn Any + Send>) {
        let message = message
            .downcast::<C::Message>()
            .unwrap_or_else(|_| panic!("component message type changed"));
        let context = ComponentContext::with_sender(
            self.input.clone(),
            message_sender::<C>(self.path.clone(), Arc::clone(&self.dispatcher)),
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
        self.component.view(&self.input, &mut context)
    }
}

fn message_sender<C: Component>(
    path: Vec<Key>,
    dispatcher: MessageDispatcher,
) -> Arc<dyn Fn(C::Message) + Send + Sync> {
    Arc::new(move |message| dispatcher(path.clone(), Box::new(message)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::Node;

    struct Counter {
        value: i32,
    }

    impl Component for Counter {
        type Input = i32;
        type Message = bool;

        fn create(input: &i32, _: &ComponentContext<Self>) -> Self {
            Self { value: *input }
        }

        fn update(&mut self, increment: bool, _: &ComponentContext<Self>) {
            if increment {
                self.value += 1;
            }
        }

        fn view(&self, input: &i32, _: &mut ViewContext<Self>) -> View {
            View::text(format!("{}:{}", input, self.value))
        }
    }

    #[test]
    fn retained_component_applies_input_and_message_without_recreation() {
        let dispatcher: MessageDispatcher = Arc::new(|_, _| {});
        let factory = TypedFactory::<Counter> {
            input: Mutex::new(4),
        };
        let mut instance = factory.create(vec![Key::from("counter")], dispatcher.clone());

        assert!(instance.input_matches(&4));
        instance.update(Box::new(true));
        instance.input_changed(&5);

        let view = instance.view(
            vec![Key::from("counter")],
            dispatcher,
            &ContextEnvironment::default(),
        );
        let Node::TextBlock { text, .. } = view.0 else {
            panic!("counter returned an unexpected node");
        };
        assert_eq!(text, "5:5");
    }
}
