use std::marker::PhantomData;
use std::sync::Arc;

use crate::View;

#[derive(Clone)]
pub struct Callback<T> {
    handler: Arc<dyn Fn(T) + Send + Sync>,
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

pub struct ComponentContext<C: Component> {
    marker: PhantomData<fn() -> C>,
}

impl<C: Component> ComponentContext<C> {
    pub(crate) fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

pub struct ViewContext<C: Component> {
    send: Arc<dyn Fn(C::Message) + Send + Sync>,
}

impl<C: Component> ViewContext<C> {
    pub(crate) fn new(send: impl Fn(C::Message) + Send + Sync + 'static) -> Self {
        Self {
            send: Arc::new(send),
        }
    }

    pub fn callback<T: Send + 'static>(
        &self,
        map: impl Fn(T) -> C::Message + Send + Sync + 'static,
    ) -> Callback<T> {
        let send = Arc::clone(&self.send);
        Callback::new(move |value| send(map(value)))
    }

    pub fn message(&self, message: C::Message) -> Callback<()>
    where
        C::Message: Clone + Send + Sync + 'static,
    {
        let send = Arc::clone(&self.send);
        Callback::new(move |()| send(message.clone()))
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

pub trait Component: Sized + Send + 'static {
    type Input: Send + 'static;
    type Message: Send + Sync + 'static;

    fn create(input: &Self::Input, context: &ComponentContext<Self>) -> Self;

    fn update(&mut self, _message: Self::Message, _context: &ComponentContext<Self>) {}

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View;
}
