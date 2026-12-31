use crate::controls::*;
use crate::pages::{
    home::{Home, HomeInput},
    settings,
};
use crate::registry::{self, ALL_CONTROLS, CATEGORIES};
use crate::router;
use uwp_reactor::*;

pub struct Gallery {
    selected: String,
    history: Vec<String>,
    theme: WindowTheme,
    query: std::rc::Rc<str>,
    width: f64,
    open: bool,
}

#[derive(Clone)]
pub enum Message {
    Back,
    Navigate(String),
    Select(Option<std::rc::Rc<str>>),
    Search(std::rc::Rc<str>),
    Theme(WindowTheme),
    Size(WindowSize),
    Pane(bool),
}

fn nav_item(tag: &str, label: &str, symbol: Symbol, selected: &str) -> KeyedView {
    keyed(
        tag,
        NavigationViewItem::new()
            .tag(tag)
            .content(label)
            .icon(symbol)
            .is_selected(tag == selected),
    )
}

fn title(tag: &str) -> &str {
    match tag {
        "home" => "Home",
        "settings" => "Settings",
        _ => CATEGORIES
            .iter()
            .find(|name| registry::category_tag(name) == tag)
            .copied()
            .or_else(|| ALL_CONTROLS.iter().find(|c| c.tag == tag).map(|c| c.title))
            .unwrap_or(tag),
    }
}

fn column_count(available: f64) -> i32 {
    if available >= 756.0 {
        3
    } else if available >= 510.0 {
        2
    } else {
        1
    }
}

impl Gallery {
    fn navigate(&mut self, tag: String) {
        if !self.query.is_empty() {
            self.query = "".into();
        }
        if tag != self.selected {
            self.history
                .push(std::mem::replace(&mut self.selected, tag));
        }
        if self.width < 780.0 {
            self.open = false;
        }
    }

    fn page(&self, cx: &mut ViewContext<Self>) -> View {
        let navigate = cx.callback(Message::Navigate);
        let query = self.query.trim();
        if !query.is_empty() {
            let matches = registry::search(query);
            let label = match matches.len() {
                0 => format!("No matches for “{query}”"),
                1 => format!("1 result for “{query}”"),
                n => format!("{n} results for “{query}”"),
            };
            return scroll(StackPanel::new().spacing(16.0).children((
                page_header("Search", &label),
                control_list(&matches, navigate),
            )));
        }
        let available = self.width - if self.open { 236.0 } else { 48.0 };
        match self.selected.as_str() {
            "home" => View::component::<Home>(HomeInput {
                columns: column_count(available),
                navigate,
            }),
            "settings" => settings::settings_page(self.theme, cx.callback(Message::Theme)),
            tag => {
                if let Some(&name) = CATEGORIES
                    .iter()
                    .find(|name| registry::category_tag(name) == tag)
                {
                    let list = registry::controls_in_category(name);
                    scroll(
                        StackPanel::new()
                            .spacing(12.0)
                            .children((page_header(name, ""), control_list(&list, navigate))),
                    )
                } else {
                    router::route(tag).expect("registered gallery destination")
                }
            }
        }
    }
}
impl Component for Gallery {
    type Input = ();
    type Message = Message;
    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            selected: "home".into(),
            history: Vec::new(),
            query: "".into(),
            theme: WindowTheme::System,
            width: 800.0,
            open: true,
        }
    }
    fn update(&mut self, message: Message, _: &ComponentContext<Self>) {
        match message {
            Message::Back if !self.query.is_empty() => self.query = "".into(),
            Message::Back => {
                if let Some(tag) = self.history.pop() {
                    self.selected = tag;
                }
            }
            Message::Navigate(tag) => self.navigate(tag),
            Message::Select(Some(tag)) => self.navigate(tag.to_string()),
            Message::Select(None) => {}
            Message::Search(text) => self.query = text,
            Message::Theme(theme) => self.theme = theme,
            Message::Pane(value) => self.open = value,
            Message::Size(size) => {
                if (self.width >= 780.0) != (size.width >= 780.0) {
                    self.open = size.width >= 780.0;
                }
                self.width = size.width;
            }
        }
    }
    fn view(&self, _: &(), cx: &mut ViewContext<Self>) -> View {
        cx.window_title(format!("{} - UWP Controls Gallery", title(&self.selected)));
        cx.window_visuals(
            WindowVisuals::new()
                .client_size(1180.0, 820.0)
                .theme(self.theme),
        );
        cx.on_window_size(cx.callback(Message::Size));
        let mut items = vec![nav_item("home", "Home", Symbol::Home, &self.selected)];
        for &category in CATEGORIES {
            items.push(nav_item(
                &registry::category_tag(category),
                category,
                category_symbol(category),
                &self.selected,
            ));
        }
        items.push(nav_item(
            "settings",
            "Settings",
            Symbol::Setting,
            &self.selected,
        ));

        let body = self.page(cx);
        let key = if self.query.trim().is_empty() {
            &self.selected
        } else {
            "search"
        };
        let page = Grid::new().keyed_children([keyed(key, body)]);
        let mut content = Grid::new()
            .background(ThemeBrush::SolidBackground)
            .rows([GridLength::Auto, GridLength::STAR]);
        let mut children: Vec<KeyedView> = Vec::new();
        if !self.history.is_empty() || !self.query.is_empty() {
            let label = if !self.query.is_empty() {
                title(&self.selected)
            } else {
                self.history.last().map(|s| title(s)).unwrap_or("Home")
            };
            children.push(keyed(
                "back",
                Button::new()
                    .style(ButtonStyle::Subtle)
                    .margin(Thickness::new(20.0, 8.0, 0.0, 0.0))
                    .on_click(cx.message(Message::Back))
                    .automation_name("Back")
                    .content(
                        StackPanel::new()
                            .orientation(Orientation::Horizontal)
                            .spacing(10.0)
                            .children((glyph("\u{E72B}", 16.0), label)),
                    ),
            ));
        }
        children.push(keyed("page", page.grid_row(1)));
        content = content.keyed_children(children);

        let mut navigation = NavigationView::new()
            .pane_display_mode(if self.width >= 780.0 {
                NavigationViewPaneDisplayMode::Left
            } else {
                NavigationViewPaneDisplayMode::Auto
            })
            .open_pane_length(236.0)
            .is_settings_visible(false)
            .always_show_header(false)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .pane_title("Controls Gallery")
            .is_pane_open(self.open)
            .on_is_pane_open_changed(cx.callback(Message::Pane))
            .on_selected_tag_changed(cx.callback(Message::Select))
            .keyed_menu_items(items)
            .content(content);
        if self.open {
            navigation = navigation.pane_custom_content(
                AutoSuggestBox::new()
                    .automation_name("Find a control")
                    .margin(Thickness::new(12.0, 4.0, 12.0, 12.0))
                    .placeholder_text("Find a control")
                    .text(self.query.clone())
                    .query_icon(Symbol::Find)
                    .on_text_changed(cx.callback(Message::Search)),
            );
        }
        navigation.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_fit_the_viewport() {
        assert_eq!(column_count(320.0), 1);
        assert_eq!(column_count(650.0), 2);
        assert_eq!(column_count(800.0), 3);
    }
}
