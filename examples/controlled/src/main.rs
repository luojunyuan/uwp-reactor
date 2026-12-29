#![cfg_attr(windows, windows_subsystem = "windows")]

use uwp_reactor::{
    App, Component, ComponentContext, Slider, StackPanel, TextBlock, TextBox, View, ViewContext,
};

struct Controlled {
    text: String,
    value: f64,
}

enum Message {
    Text(String),
    Value(f64),
}

impl Component for Controlled {
    type Input = ();
    type Message = Message;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            text: String::new(),
            value: 5.0,
        }
    }

    fn update(&mut self, message: Message, _: &ComponentContext<Self>) {
        match message {
            Message::Text(text) => self.text = text,
            Message::Value(value) => self.value = value,
        }
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        StackPanel::new()
            .spacing(8.0)
            .children(vec![
                View::from(
                    TextBox::new()
                        .text(self.text.clone())
                        .placeholder_text("Type here")
                        .on_text_changed(context.callback(Message::Text)),
                ),
                View::from(TextBlock::new().text(self.text.clone())),
                View::from(
                    Slider::new()
                        .minimum(0.0)
                        .maximum(10.0)
                        .value(self.value)
                        .on_value_changed(context.callback(Message::Value)),
                ),
                View::from(TextBlock::new().text(format!("Slider value: {:.1}", self.value))),
            ])
            .into()
    }
}

fn main() {
    App::run_component::<Controlled>(()).expect("failed to start UWP controlled sample");
}
