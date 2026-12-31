//! Shared Windows 10 gallery typography, samples and navigation.

use uwp_reactor::*;

pub fn asset_uri(name: &str) -> String {
    format!("ms-appx:///Samples/{name}")
}

pub fn key_label(key: &Key) -> String {
    key.as_str()
        .unwrap()
        .split('-')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Loads a bundled asset as an `Image`, or returns `None` when `name` is blank.
pub fn asset_image(name: &str, width: f64, height: f64) -> Option<View> {
    if name.is_empty() {
        return None;
    }
    Some(
        Image::new()
            .source(asset_uri(name))
            .unwrap()
            .width(width)
            .height(height)
            .stretch(Stretch::Uniform)
            .into(),
    )
}

pub fn page_header(title: &str, description: &str) -> View {
    let mut items = vec![
        TextBlock::new()
            .text(title)
            .font_size(32.0)
            .font_weight(FontWeight::SEMI_LIGHT)
            .text_wrapping(TextWrapping::Wrap)
            .into(),
    ];
    if !description.is_empty() {
        items.push(
            TextBlock::new()
                .text(description)
                .font_size(15.0)
                .text_wrapping(TextWrapping::Wrap)
                .opacity(0.76)
                .into(),
        );
    }
    StackPanel::new().spacing(8.0).children(items).into()
}

pub fn section(title: &str) -> TextBlock {
    TextBlock::new()
        .text(title)
        .font_size(20.0)
        .text_wrapping(TextWrapping::Wrap)
        .font_weight(FontWeight::SEMI_BOLD)
}

pub fn sample_card(title: &str, sample: impl Into<View>) -> View {
    StackPanel::new()
        .spacing(12.0)
        .children((
            section(title),
            Border::new()
                .border_thickness(1.0)
                .border_brush(ThemeBrush::CardStroke)
                .padding(20.0)
                .content(sample),
        ))
        .into()
}

pub fn page_content(
    title: &str,
    description: &str,
    samples: impl IntoIterator<Item = KeyedView>,
) -> View {
    let content = std::iter::once(keyed("header", page_header(title, description))).chain(samples);
    scroll(StackPanel::new().spacing(28.0).keyed_children(content))
}

pub fn scroll(content: impl Into<View>) -> View {
    ScrollViewer::new()
        .content(
            Border::new()
                .padding(Thickness::new(32.0, 20.0, 32.0, 40.0))
                .content(content),
        )
        .into()
}

pub fn glyph(value: &str, size: f64) -> FontIcon {
    FontIcon::new().glyph(value).font_size(size)
}

pub fn destination(label: &str, tag: &str, on_navigate: Callback<String>) -> Button {
    let tag = tag.to_string();
    Button::new()
        .style(ButtonStyle::Subtle)
        .padding(Thickness::new(12.0, 8.0, 12.0, 8.0))
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .horizontal_content_alignment(HorizontalAlignment::Stretch)
        .automation_name(label)
        .on_click(move || on_navigate.call(tag.clone()))
}

pub fn control_list(items: &[&crate::registry::ControlInfo], navigate: Callback<String>) -> View {
    let entries = items.iter().map(|info| {
        let icon =
            asset_image(info.image, 36.0, 36.0).unwrap_or_else(|| glyph("\u{E8A9}", 24.0).into());
        keyed(
            info.tag,
            destination(info.title, info.tag, navigate.clone())
                .padding(Thickness::new(8.0, 14.0, 12.0, 14.0))
                .content(
                    Grid::new()
                        .column_spacing(16.0)
                        .columns([GridLength::Pixel(44.0), GridLength::STAR, GridLength::Auto])
                        .children((
                            Border::new()
                                .content(icon)
                                .vertical_alignment(VerticalAlignment::Center),
                            StackPanel::new().spacing(3.0).grid_column(1).children((
                                TextBlock::new()
                                    .text(info.title)
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .font_size(16.0)
                                    .text_wrapping(TextWrapping::Wrap),
                                TextBlock::new()
                                    .text(info.description)
                                    .font_size(14.0)
                                    .text_wrapping(TextWrapping::Wrap)
                                    .opacity(0.72),
                            )),
                            glyph("\u{E76C}", 12.0).opacity(0.6).grid_column(2),
                        )),
                ),
        )
    });
    StackPanel::new().keyed_children(entries).into()
}

pub fn category_symbol(category: &str) -> Symbol {
    match category {
        "Basic Input" => Symbol::TouchPointer,
        "Collections" => Symbol::List,
        "Date and Time" => Symbol::CalendarDay,
        "Design Guidance" => Symbol::FontColor,
        "Dialogs and Flyouts" => Symbol::Comment,
        "Layout" => Symbol::DockLeft,
        "Media" => Symbol::Pictures,
        "Menus and Toolbars" => Symbol::Bullets,
        "Navigation" => Symbol::Directions,
        "Status and Info" => Symbol::Flag,
        "Text" => Symbol::Font,
        _ => Symbol::AllApps,
    }
}
