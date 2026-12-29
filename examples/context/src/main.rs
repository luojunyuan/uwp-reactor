#![cfg_attr(windows, windows_subsystem = "windows")]

use std::sync::OnceLock;

use uwp_reactor::{
    App, Button, Component, ComponentContext, Context, StackPanel, TextBlock, View, ViewContext,
    provide,
};

static THEME: OnceLock<Context<String>> = OnceLock::new();

fn theme_context() -> &'static Context<String> {
    THEME.get_or_init(|| Context::new("light".to_owned()))
}

struct Leaf;

impl Component for Leaf {
    type Input = ();
    type Message = ();

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        let theme = context.use_context(theme_context());
        TextBlock::new()
            .text(format!("Leaf sees theme = {theme}"))
            .into()
    }
}

struct ContextSample {
    theme: String,
}

impl Component for ContextSample {
    type Input = ();
    type Message = String;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            theme: "light".to_owned(),
        }
    }

    fn update(&mut self, theme: String, _: &ComponentContext<Self>) {
        self.theme = theme;
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        let pick = |theme: &'static str| {
            Button::new()
                .content(theme)
                .on_click(context.message(theme.to_owned()))
        };
        provide(
            theme_context(),
            self.theme.clone(),
            StackPanel::new().spacing(12.0).children(vec![
                View::from(TextBlock::new().text("Pick a theme")),
                StackPanel::new()
                    .spacing(8.0)
                    .children(vec![
                        View::from(pick("light")),
                        View::from(pick("dark")),
                        View::from(pick("neon")),
                    ])
                    .into(),
                View::component::<Leaf>(()),
            ]),
        )
    }
}

fn main() {
    App::run_component::<ContextSample>(()).expect("failed to start UWP context sample");
}
