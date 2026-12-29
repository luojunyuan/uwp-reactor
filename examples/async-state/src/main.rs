#![cfg_attr(windows, windows_subsystem = "windows")]

use std::time::Duration;

use uwp_reactor::{
    App, Button, Component, ComponentContext, StackPanel, TextBlock, View, ViewContext,
};

#[derive(Clone)]
enum Message {
    Bump,
    Completed(i32),
}

struct AsyncState {
    busy: bool,
    count: i32,
}

impl Component for AsyncState {
    type Input = ();
    type Message = Message;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            busy: false,
            count: 0,
        }
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::Bump if !self.busy => {
                self.busy = true;
                let count = self.count + 1;
                context.spawn_background(move || {
                    std::thread::sleep(Duration::from_millis(500));
                    Message::Completed(count)
                });
            }
            Message::Completed(count) => {
                self.count = count;
                self.busy = false;
            }
            Message::Bump => {}
        }
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        StackPanel::new()
            .spacing(8.0)
            .children(vec![
                View::from(
                    TextBlock::new()
                        .text(format!("Count: {}", self.count))
                        .font_size(24.0),
                ),
                View::from(TextBlock::new().text(if self.busy {
                    "working off the UI thread"
                } else {
                    "idle"
                })),
                View::from(
                    Button::new()
                        .content("Bump")
                        .is_enabled(!self.busy)
                        .on_click(context.message(Message::Bump)),
                ),
            ])
            .into()
    }
}

fn main() {
    App::run_component::<AsyncState>(()).expect("failed to start UWP async-state sample");
}
