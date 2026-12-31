use crate::controls::*;
use uwp_reactor::*;

pub fn settings_page(theme: WindowTheme, change: Callback<WindowTheme>) -> View {
    let choices = [
        ("Use system setting", WindowTheme::System),
        ("Light", WindowTheme::Light),
        ("Dark", WindowTheme::Dark),
    ];
    let rows = choices
        .into_iter()
        .map(|(label, value)| {
            let change = change.clone();
            RadioButton::new()
                .content(label)
                .group_name("theme")
                .is_checked(theme == value)
                .on_checked(move |checked| {
                    if checked == Some(true) {
                        change.call(value)
                    }
                })
                .into()
        })
        .collect::<Vec<View>>();
    scroll(
        StackPanel::new().spacing(16.0).children((
            page_header("Settings", ""),
            section("App theme"),
            StackPanel::new().children(rows),
            section("About"),
            TextBlock::new().text(format!(
                "UWP Controls Gallery   {}",
                env!("CARGO_PKG_VERSION")
            )),
            TextBlock::new()
                .text("Rust   /   uwp-reactor   /   Windows.UI.Xaml")
                .opacity(0.7),
        )),
    )
}
