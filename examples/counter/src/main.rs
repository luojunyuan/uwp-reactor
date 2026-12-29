#![cfg_attr(windows, windows_subsystem = "windows")]

use uwp_reactor::{
    App, Button, Component, ComponentContext, StackPanel, TextBlock, View, ViewContext,
};

struct Counter {
    count: u32,
}

impl Component for Counter {
    type Input = ();
    type Message = ();

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self { count: 0 }
    }

    fn update(&mut self, _: (), _: &ComponentContext<Self>) {
        self.count += 1;
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        StackPanel::new()
            .spacing(8.0)
            .children(vec![
                View::from(TextBlock::new().text(format!("Count: {}", self.count))),
                View::from(Button::new().content("+").on_click(context.forward())),
            ])
            .into()
    }
}

fn main() {
    App::run_component::<Counter>(()).expect("failed to start UWP counter");
}
