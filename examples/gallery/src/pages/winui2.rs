use crate::controls::*;
use std::rc::Rc;
use uwp_reactor::*;

pub struct Compare {
    selected: Rc<str>,
    active: bool,
}

#[derive(Clone)]
pub enum CompareMessage {
    Select(Option<Rc<str>>),
    Active(bool),
}

impl Component for Compare {
    type Input = ();
    type Message = CompareMessage;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            selected: "Inbox".into(),
            active: true,
        }
    }

    fn update(&mut self, message: Self::Message, _: &ComponentContext<Self>) {
        match message {
            CompareMessage::Select(Some(title)) => self.selected = title,
            CompareMessage::Select(None) => {}
            CompareMessage::Active(active) => self.active = active,
        }
    }

    fn view(&self, _: &(), cx: &mut ViewContext<Self>) -> View {
        let choices = [("Inbox", Symbol::Mail), ("Drafts", Symbol::Edit)];
        let system = NavigationView::new()
            .height(120.0)
            .pane_display_mode(NavigationViewPaneDisplayMode::Top)
            .is_settings_visible(false)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .keyed_menu_items(choices.map(|(title, icon)| {
                keyed(
                    title,
                    NavigationViewItem::new()
                        .tag(title)
                        .content(title)
                        .icon(icon)
                        .is_selected(self.selected.as_ref() == title),
                )
            }))
            .on_selected_tag_changed(cx.callback(CompareMessage::Select))
            .content(
                Border::new()
                    .padding(16.0)
                    .content(format!("System / {}", self.selected)),
            );
        let winui = muxc::NavigationView::new()
            .height(120.0)
            .pane_display_mode(NavigationViewPaneDisplayMode::Top)
            .is_settings_visible(false)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .keyed_menu_items(choices.map(|(title, icon)| {
                keyed(
                    title,
                    muxc::NavigationViewItem::new()
                        .tag(title)
                        .content(title)
                        .icon(icon)
                        .is_selected(self.selected.as_ref() == title),
                )
            }))
            .on_selected_tag_changed(cx.callback(CompareMessage::Select))
            .content(
                Border::new()
                    .padding(16.0)
                    .content(format!("WinUI 2 / {}", self.selected)),
            );
        page_content(
            "System and WinUI controls",
            &format!(
                "Resources set to {:?}. Change the theme in Settings. Selecting a folder updates both navigation bars.",
                crate::start::resources()
            ),
            [
                keyed(
                    "rings",
                    sample_card(
                        "ProgressRing",
                        StackPanel::new().spacing(16.0).children((
                            StackPanel::new()
                                .orientation(Orientation::Horizontal)
                                .spacing(32.0)
                                .children((
                                    StackPanel::new().spacing(8.0).children((
                                        ProgressRing::new()
                                            .width(40.0)
                                            .height(40.0)
                                            .is_active(self.active),
                                        "System",
                                    )),
                                    StackPanel::new().spacing(8.0).children((
                                        muxc::ProgressRing::new()
                                            .width(40.0)
                                            .height(40.0)
                                            .is_active(self.active),
                                        "WinUI 2",
                                    )),
                                    StackPanel::new().spacing(8.0).children((
                                        muxc::ProgressRing::new()
                                            .width(40.0)
                                            .height(40.0)
                                            .is_active(self.active)
                                            .is_indeterminate(false)
                                            .value(65.0),
                                        "WinUI 2 · 65%",
                                    )),
                                )),
                            ToggleSwitch::new()
                                .header("Active")
                                .is_on(self.active)
                                .on_toggled(cx.callback(CompareMessage::Active)),
                        )),
                    ),
                ),
                keyed(
                    "system",
                    sample_card("Windows.UI.Xaml.Controls.NavigationView", system),
                ),
                keyed(
                    "mux",
                    sample_card("Microsoft.UI.Xaml.Controls.NavigationView", winui),
                ),
            ],
        )
    }
}

pub struct Feedback {
    count: Option<f64>,
    severity: Option<usize>,
    open: bool,
    expanded: bool,
    tip: bool,
}

#[derive(Clone)]
pub enum FeedbackMessage {
    Count(Option<f64>),
    Severity(Option<usize>),
    Open(bool),
    Expanded(bool),
    Tip(bool),
    Reset,
}

impl Component for Feedback {
    type Input = ();
    type Message = FeedbackMessage;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            count: Some(3.0),
            severity: Some(1),
            open: true,
            expanded: true,
            tip: false,
        }
    }

    fn update(&mut self, message: Self::Message, _: &ComponentContext<Self>) {
        match message {
            FeedbackMessage::Count(value) => self.count = value,
            FeedbackMessage::Severity(value) => {
                self.severity = value;
                self.open = true;
            }
            FeedbackMessage::Open(value) => self.open = value,
            FeedbackMessage::Expanded(value) => self.expanded = value,
            FeedbackMessage::Tip(value) => self.tip = value,
            FeedbackMessage::Reset => {
                self.count = Some(3.0);
                self.tip = false;
            }
        }
    }

    fn view(&self, _: &(), cx: &mut ViewContext<Self>) -> View {
        use muxc::InfoBarSeverity::*;
        let (severity, message) = match self.severity {
            Some(1) => (Success, "Your messages are up to date."),
            Some(2) => (Warning, "Your mailbox is almost full."),
            Some(3) => (Error, "Could not sync your messages. Try again later."),
            _ => (Informational, "Checking for new messages…"),
        };
        page_content(
            "Input and feedback",
            "Change the number to update the badge. Clear the editor to display a dot.",
            [
                keyed(
                    "badge",
                    sample_card(
                        "NumberBox, ImageIcon and InfoBadge",
                        Grid::new()
                            .columns([
                                GridLength::STAR.max(200.0),
                                GridLength::Auto,
                                GridLength::Auto,
                            ])
                            .column_spacing(12.0)
                            .children((
                                muxc::NumberBox::new()
                                    .header("Unread messages")
                                    .minimum(0.0)
                                    .maximum(99.0)
                                    .value(self.count)
                                    .spin_button_placement_mode(
                                        muxc::NumberBoxSpinButtonPlacementMode::Inline,
                                    )
                                    .on_value_changed(cx.callback(FeedbackMessage::Count)),
                                muxc::ImageIcon::new()
                                    .grid_column(1)
                                    .source(asset_uri("Image.png"))
                                    .unwrap()
                                    .width(28.0)
                                    .height(28.0)
                                    .vertical_alignment(VerticalAlignment::Center),
                                muxc::InfoBadge::new()
                                    .grid_column(2)
                                    .value(self.count.map_or(-1, |v| v.round() as i32))
                                    .vertical_alignment(VerticalAlignment::Center),
                            )),
                    ),
                ),
                keyed(
                    "bar",
                    sample_card(
                        "Expander, RadioButtons and InfoBar",
                        muxc::Expander::new()
                            .header("Notification settings")
                            .horizontal_alignment(HorizontalAlignment::Stretch)
                            .horizontal_content_alignment(HorizontalAlignment::Stretch)
                            .is_expanded(self.expanded)
                            .on_is_expanded_changed(cx.callback(FeedbackMessage::Expanded))
                            .content(
                                StackPanel::new().spacing(14.0).children((
                                    muxc::RadioButtons::new()
                                        .header("Severity")
                                        .max_columns(4)
                                        .items_source([
                                            "Information",
                                            "Success",
                                            "Warning",
                                            "Error",
                                        ])
                                        .selected_index(self.severity)
                                        .on_selection_changed(
                                            cx.callback(FeedbackMessage::Severity),
                                        ),
                                    muxc::InfoBar::new()
                                        .title("Inbox")
                                        .message(message)
                                        .severity(severity)
                                        .is_open(self.open)
                                        .on_closed(cx.message(FeedbackMessage::Open(false))),
                                    Button::new()
                                        .content("Show notification")
                                        .is_enabled(!self.open)
                                        .on_click(cx.message(FeedbackMessage::Open(true))),
                                )),
                            ),
                    ),
                ),
                keyed(
                    "tip",
                    sample_card(
                        "TeachingTip",
                        Grid::new().children((
                            Button::new()
                                .style(ButtonStyle::Accent)
                                .content("Show tip")
                                .on_click(cx.message(FeedbackMessage::Tip(true))),
                            muxc::TeachingTip::new()
                                .title("Unread messages")
                                .subtitle("You can reset the badge to its original value.")
                                .action_button_content("Reset to 3")
                                .close_button_content("Dismiss")
                                .is_light_dismiss_enabled(true)
                                .is_open(self.tip)
                                .on_action_button_click(cx.message(FeedbackMessage::Reset))
                                .on_closed(cx.message(FeedbackMessage::Tip(false))),
                        )),
                    ),
                ),
            ],
        )
    }
}

pub struct Collections {
    tabs: Vec<Key>,
    selected: Option<usize>,
    next: usize,
    folder: Rc<str>,
}

#[derive(Clone)]
pub enum CollectionMessage {
    Add,
    Select(Option<usize>),
    Close(Key),
    Reorder(Vec<Key>),
    Folder(Rc<str>),
}

impl Component for Collections {
    type Input = ();
    type Message = CollectionMessage;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            tabs: vec!["Note 1".into(), "Note 2".into()],
            selected: Some(0),
            next: 3,
            folder: "Projects".into(),
        }
    }

    fn update(&mut self, message: Self::Message, _: &ComponentContext<Self>) {
        match message {
            CollectionMessage::Folder(folder) => self.folder = folder,
            CollectionMessage::Add => {
                self.selected = Some(self.tabs.len());
                self.tabs.push(format!("Note {}", self.next).into());
                self.next += 1;
            }
            CollectionMessage::Select(index) => self.selected = index,
            CollectionMessage::Close(key) => {
                let active = self.selected.and_then(|i| self.tabs.get(i)).cloned();
                self.tabs.retain(|item| item != &key);
                self.selected = self
                    .tabs
                    .iter()
                    .position(|k| Some(k) == active.as_ref())
                    .or_else(|| self.tabs.len().checked_sub(1));
            }
            CollectionMessage::Reorder(keys) => {
                if let Some(active) = self.selected.and_then(|i| self.tabs.get(i)) {
                    self.selected = keys.iter().position(|k| k == active);
                }
                self.tabs = keys;
            }
        }
    }

    fn view(&self, _: &(), cx: &mut ViewContext<Self>) -> View {
        let rows = VirtualSource::new(
            0,
            1000,
            |i| i,
            |i| {
                Border::new()
                    .padding(8.0)
                    .content(format!("Document {}", i + 1))
            },
        );
        page_content(
            "Tabs and collections",
            "Add, close or drag a tab. Each tab keeps its own editor when the order changes.",
            [
                keyed(
                    "breadcrumb",
                    sample_card(
                        "BreadcrumbBar",
                        StackPanel::new().spacing(8.0).children((
                            muxc::BreadcrumbBar::new()
                                .items_source(["Home", "Documents", "Projects"])
                                .on_item_clicked(cx.callback(CollectionMessage::Folder)),
                            format!("Selected folder: {}", self.folder),
                        )),
                    ),
                ),
                keyed(
                    "tabs",
                    sample_card(
                        "TabView and TabViewItem",
                        muxc::TabView::new()
                            .height(150.0)
                            .can_reorder_tabs(true)
                            .is_add_tab_button_visible(true)
                            .keyed_tab_items(self.tabs.iter().map(|key| {
                                let name = key.as_str().unwrap();
                                keyed(
                                    key.clone(),
                                    muxc::TabViewItem::new()
                                        .header(name)
                                        .is_closable(true)
                                        .content(
                                            Border::new().padding(12.0).content(
                                                TextBox::new()
                                                    .placeholder_text(format!("Write in {name}")),
                                            ),
                                        ),
                                )
                            }))
                            .selected_index(self.selected)
                            .on_add_tab_button_click(cx.message(CollectionMessage::Add))
                            .on_selection_changed(cx.callback(CollectionMessage::Select))
                            .on_close_requested(cx.callback(CollectionMessage::Close))
                            .on_reordered(cx.callback(CollectionMessage::Reorder)),
                    ),
                ),
                keyed(
                    "repeater",
                    sample_card(
                        "ItemsRepeater · 1,000 documents",
                        ScrollViewer::new()
                            .height(200.0)
                            .content(muxc::ItemsRepeater::new().virtual_source(rows)),
                    ),
                ),
            ],
        )
    }
}
