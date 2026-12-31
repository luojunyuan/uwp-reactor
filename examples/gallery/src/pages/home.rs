use crate::controls::*;
use crate::registry::{self, CATEGORIES};
use uwp_reactor::*;

#[derive(Clone, PartialEq)]
pub struct HomeInput {
    pub columns: i32,
    pub navigate: Callback<String>,
}

pub struct Home {
    count: u32,
    text: std::rc::Rc<str>,
    volume: f64,
    enabled: bool,
    checked: bool,
    index: usize,
}

#[derive(Clone)]
pub enum Message {
    Click,
    Edit(std::rc::Rc<str>),
    Volume(f64),
    Enable(bool),
    Check(Option<bool>),
    Select(Option<usize>),
}

impl Component for Home {
    type Input = HomeInput;
    type Message = Message;
    fn create(_: &HomeInput, _: &ComponentContext<Self>) -> Self {
        Self {
            count: 0,
            text: "".into(),
            volume: 65.0,
            enabled: true,
            checked: true,
            index: 0,
        }
    }

    fn update(&mut self, msg: Message, _: &ComponentContext<Self>) {
        match msg {
            Message::Click => self.count += 1,
            Message::Edit(text) => self.text = text,
            Message::Volume(value) => self.volume = value,
            Message::Enable(value) => self.enabled = value,
            Message::Check(value) => self.checked = value.unwrap_or_default(),
            Message::Select(Some(index)) => self.index = index,
            Message::Select(None) => {}
        }
    }

    fn view(&self, input: &HomeInput, cx: &mut ViewContext<Self>) -> View {
        let columns = input.columns;
        let preview = |i: i32, tag: &'static str, label: &str, content: View| {
            keyed(
                tag,
                Border::new()
                    .grid_row(i / columns)
                    .grid_column(i % columns)
                    .border_thickness(1.0)
                    .border_brush(ThemeBrush::CardStroke)
                    .content(
                        Grid::new()
                            .rows([GridLength::Pixel(94.0), GridLength::Auto])
                            .children((
                                Border::new()
                                    .padding(16.0)
                                    .vertical_alignment(VerticalAlignment::Center)
                                    .horizontal_alignment(HorizontalAlignment::Center)
                                    .content(content),
                                Border::new()
                                    .grid_row(1)
                                    .background(ThemeBrush::CardBackground)
                                    .content(
                                        destination(label, tag, input.navigate.clone()).content(
                                            Grid::new()
                                                .columns([GridLength::STAR, GridLength::Auto])
                                                .children((
                                                    TextBlock::new()
                                                        .text(label)
                                                        .font_size(14.0)
                                                        .font_weight(FontWeight::SEMI_BOLD),
                                                    glyph("\u{E76C}", 12.0)
                                                        .grid_column(1)
                                                        .opacity(0.7),
                                                )),
                                        ),
                                    ),
                            )),
                    ),
            )
        };
        let demos = Grid::new()
            .column_spacing(12.0)
            .row_spacing(12.0)
            .columns(vec![GridLength::STAR; columns as usize])
            .rows(vec![GridLength::Auto; 6 / columns as usize])
            .keyed_children([
                preview(
                    0,
                    "button",
                    "Button",
                    Button::new()
                        .style(ButtonStyle::Accent)
                        .content(if self.count == 0 {
                            "Click me".to_owned()
                        } else {
                            format!("Clicks: {}", self.count)
                        })
                        .on_click(cx.message(Message::Click))
                        .into(),
                ),
                preview(
                    1,
                    "toggle-switch",
                    "ToggleSwitch",
                    ToggleSwitch::new()
                        .is_on(self.enabled)
                        .on_toggled(cx.callback(Message::Enable))
                        .into(),
                ),
                preview(
                    2,
                    "slider",
                    "Slider",
                    Slider::new()
                        .width(164.0)
                        .value(self.volume)
                        .maximum(100.0)
                        .minimum(0.0)
                        .on_value_changed(cx.callback(Message::Volume))
                        .into(),
                ),
                preview(
                    3,
                    "text-box",
                    "TextBox",
                    TextBox::new()
                        .width(164.0)
                        .text(self.text.clone())
                        .placeholder_text("Enter text")
                        .on_text_changed(cx.callback(Message::Edit))
                        .into(),
                ),
                preview(
                    4,
                    "combo-box",
                    "ComboBox",
                    ComboBox::new()
                        .width(164.0)
                        .items_source(["Seattle", "Berlin", "Shanghai", "Tokyo"])
                        .selected_index(self.index)
                        .on_selection_changed(cx.callback(Message::Select))
                        .into(),
                ),
                preview(
                    5,
                    "check-box",
                    "CheckBox",
                    CheckBox::new()
                        .content("Remember me")
                        .is_checked(self.checked)
                        .on_is_checked_changed(cx.callback(Message::Check))
                        .into(),
                ),
            ]);
        let groups = Grid::new()
            .column_spacing(12.0)
            .columns(vec![GridLength::STAR; columns as usize])
            .rows(vec![
                GridLength::Auto;
                CATEGORIES.len().div_ceil(columns as usize)
            ])
            .keyed_children(CATEGORIES.iter().enumerate().map(|(i, &name)| {
                let tag = registry::category_tag(name);
                let count = registry::controls_in_category(name).len();
                keyed(
                    name,
                    destination(name, &tag, input.navigate.clone())
                        .grid_row(i as i32 / columns)
                        .grid_column(i as i32 % columns)
                        .padding(Thickness::new(4.0, 14.0, 8.0, 14.0))
                        .content(
                            Grid::new()
                                .column_spacing(12.0)
                                .columns([
                                    GridLength::Pixel(32.0),
                                    GridLength::STAR,
                                    GridLength::Auto,
                                ])
                                .children((
                                    SymbolIcon::new().symbol(category_symbol(name)),
                                    TextBlock::new()
                                        .grid_column(1)
                                        .text(name)
                                        .text_wrapping(TextWrapping::Wrap),
                                    TextBlock::new()
                                        .grid_column(2)
                                        .text(count.to_string())
                                        .opacity(0.65),
                                )),
                        ),
                )
            }));
        scroll(StackPanel::new().spacing(16.0).children((
            page_header("UWP Controls Gallery", ""),
            section("Common controls"),
            demos,
            section("Categories").margin(Thickness::new(0.0, 12.0, 0.0, 0.0)),
            groups,
        )))
    }
}
