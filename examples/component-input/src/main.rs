#![cfg_attr(windows, windows_subsystem = "windows")]

use uwp_reactor::{
    App, Button, Component, ComponentContext, StackPanel, TextBlock, TextBox, View, ViewContext,
    component,
};

#[derive(Clone, PartialEq)]
struct GreetingInput {
    clicks: u32,
    name: String,
}

struct Greeting;

impl Component for Greeting {
    type Input = GreetingInput;
    type Message = ();

    fn create(_: &GreetingInput, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, input: &GreetingInput, _: &mut ViewContext<Self>) -> View {
        StackPanel::new()
            .spacing(4.0)
            .children(vec![
                View::from(
                    TextBlock::new()
                        .text(format!("Hello, {}!", input.name))
                        .font_size(20.0),
                ),
                View::from(TextBlock::new().text(format!("Clicks: {}", input.clicks))),
            ])
            .into()
    }
}

struct ComponentInputSample {
    clicks: u32,
    name: String,
}

impl Component for ComponentInputSample {
    type Input = ();
    type Message = Message;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            clicks: 0,
            name: "world".to_owned(),
        }
    }

    fn update(&mut self, message: Message, _: &ComponentContext<Self>) {
        match message {
            Message::Click => self.clicks += 1,
            Message::Name(name) => self.name = name,
        }
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        StackPanel::new()
            .spacing(12.0)
            .children(vec![
                View::from(TextBlock::new().text("Component input").font_size(24.0)),
                View::from(component::<Greeting>(
                    "greeting",
                    GreetingInput {
                        clicks: self.clicks,
                        name: self.name.clone(),
                    },
                )),
                View::from(
                    TextBox::new()
                        .text(self.name.clone())
                        .placeholder_text("Name")
                        .on_text_changed(context.callback(Message::Name)),
                ),
                View::from(
                    Button::new()
                        .content("Click me")
                        .on_click(context.message(Message::Click)),
                ),
            ])
            .into()
    }
}

#[derive(Clone)]
enum Message {
    Click,
    Name(String),
}

fn main() {
    App::run_component::<ComponentInputSample>(())
        .expect("failed to start UWP component-input sample");
}
