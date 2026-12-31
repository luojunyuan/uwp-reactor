#![windows_subsystem = "windows"]

#[path = "../../start.rs"]
mod start;

use uwp_reactor::*;

#[derive(Clone, Copy)]
enum CounterMessage {
    Decrement,
    Increment,
    #[cfg(feature = "winui2")]
    Edit(Option<f64>),
}

struct CounterWindow {
    count: i32,
}

impl Component for CounterWindow {
    type Message = CounterMessage;
    type Input = u32;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self { count: 0 }
    }

    fn update(&mut self, message: CounterMessage, _context: &ComponentContext<Self>) {
        match message {
            CounterMessage::Decrement => self.count = self.count.saturating_sub(1),
            CounterMessage::Increment => self.count = self.count.saturating_add(1),
            #[cfg(feature = "winui2")]
            CounterMessage::Edit(value) => self.count = value.unwrap_or_default().round() as i32,
        }
    }

    fn view(&self, number: &u32, context: &mut ViewContext<Self>) -> View {
        context.window_title(format!("Counter window #{number}"));
        let height = if cfg!(feature = "winui2") {
            320.0
        } else {
            220.0
        };
        context.window_visuals(WindowVisuals::new().client_size(320.0, height));
        Border::new()
            .padding(Thickness::uniform(24.0))
            .content(
                StackPanel::new().spacing(12.0).children((
                    TextBlock::new().text("Independent counter").font_size(20.0),
                    TextBlock::new()
                        .text(format!("Count: {}", self.count))
                        .font_size(28.0),
                    #[cfg(feature = "winui2")]
                    muxc::NumberBox::new()
                        .header(format!("WinUI 2 · {:?}", start::resources()))
                        .minimum(i32::MIN as f64)
                        .maximum(i32::MAX as f64)
                        .value(self.count as f64)
                        .spin_button_placement_mode(muxc::NumberBoxSpinButtonPlacementMode::Inline)
                        .on_value_changed(context.callback(CounterMessage::Edit)),
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .spacing(8.0)
                        .children((
                            Button::new()
                                .on_click(context.message(CounterMessage::Decrement))
                                .content("-"),
                            Button::new()
                                .on_click(context.message(CounterMessage::Increment))
                                .content("+"),
                        )),
                )),
            )
            .into()
    }
}

struct SecondaryWindowSample {
    opened: u32,
}

impl Component for SecondaryWindowSample {
    type Message = ();
    type Input = ();

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self { opened: 0 }
    }

    fn update(&mut self, _message: (), context: &ComponentContext<Self>) {
        let number = self.opened + 1;
        if context.open_window::<CounterWindow>(number) {
            self.opened = number;
        }
    }

    fn view(&self, _input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        context.window_title("Secondary windows");
        Border::new()
            .padding(Thickness::uniform(24.0))
            .content(
                StackPanel::new().spacing(12.0).children((
                    #[cfg(feature = "winui2")]
                    muxc::InfoBar::new()
                        .title(format!("WinUI 2 · {:?}", start::resources()))
                        .message("Each window creates its own NumberBox.")
                        .is_closable(false)
                        .is_open(true),
                    Button::new()
                        .on_click(context.forward())
                        .content("Open counter window"),
                    format!("Windows requested: {}", self.opened),
                )),
            )
            .into()
    }
}

fn main() {
    start::run::<SecondaryWindowSample>();
}
