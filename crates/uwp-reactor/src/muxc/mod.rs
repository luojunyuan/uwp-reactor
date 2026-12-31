//! Microsoft.UI.Xaml 2.8.7 controls, enabled by the `winui2` Cargo feature.
//!
//! System controls retain their original names and may be mixed with these controls.
//!
//! ```no_run
//! use uwp_reactor::*;
//!
//! let content = StackPanel::new().children((
//!     ProgressRing::new(),
//!     muxc::ProgressRing::new().is_indeterminate(false).value(60.0),
//!     muxc::NumberBox::new().header("Quantity").value(3.0),
//! ));
//! ```

use super::generated_declarations::winui_attached_methods;
use super::*;
pub use crate::{
    NavigationViewBackButtonVisible, NavigationViewDisplayMode, NavigationViewPaneDisplayMode,
};

mod contracts;

/// Global resource dictionaries selected with [`App::with_resources`].
/// Independent of the light or dark theme selected by [`WindowTheme`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ControlsResourcesVersion {
    /// Keep system styles. WinUI controls receive local resources.
    #[default]
    System,
    /// Classic Fluent styles (Windows 10).
    Version1,
    /// Updated Fluent styles (Windows 11).
    Version2,
}

macro_rules! controls {
    ($($name:ident),+ $(,)?) => {
        mod kinds {
            #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
            pub enum Kind { $($name),+ }
        }
        pub(crate) use kinds::Kind;

        #[cfg(test)]
        impl Kind {
            pub(crate) const ALL: &[Self] = &[$(Self::$name),+];
        }

        $(
            #[derive(Clone, Debug, PartialEq)]
            pub struct $name(Declaration);

            impl $name {
                pub fn new() -> Self {
                    Self(Declaration::new(ObjectType::Muxc(Kind::$name)))
                }

                winui_attached_methods!();
            }

            impl Default for $name {
                fn default() -> Self { Self::new() }
            }

            impl From<$name> for View {
                fn from(control: $name) -> Self {
                    Self(DeclaredNode::Object(control.0))
                }
            }
        )+
    };
}

controls!(
    NavigationView,
    NavigationViewItem,
    ProgressRing,
    NumberBox,
    InfoBar,
    InfoBadge,
    Expander,
    ImageIcon,
    RadioButtons,
    PipsPager,
    BreadcrumbBar,
    ItemsRepeater,
    TabView,
    TabViewItem,
    TeachingTip,
);

macro_rules! enum_property {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        #[non_exhaustive]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name { $($variant),+ }

        impl $name {
            const TYPE: ValueType = ValueType::Enum {
                kind: stringify!($name),
                variants: &[$(stringify!($variant)),+],
            };
            fn property_value(self) -> PropertyValue {
                PropertyValue::Enum {
                    kind: stringify!($name),
                    variant: match self { $(Self::$variant => stringify!($variant)),+ },
                }
            }
        }
    };
}

enum_property!(NumberBoxSpinButtonPlacementMode {
    Hidden,
    Compact,
    Inline
});
enum_property!(InfoBarSeverity {
    Informational,
    Success,
    Warning,
    Error
});
enum_property!(TeachingTipPlacementMode {
    Auto,
    Top,
    Bottom,
    Left,
    Right,
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    LeftTop,
    LeftBottom,
    RightTop,
    RightBottom,
    Center,
});

macro_rules! property {
    ($method:ident, $id:ident, bool) => {
        pub fn $method(mut self, value: bool) -> Self {
            self.0 = self.0.property(PropertyId::$id, PropertyValue::Bool(value));
            self
        }
    };
    ($method:ident, $id:ident, str) => {
        pub fn $method(mut self, value: impl AsRef<str>) -> Self {
            self.0 = self.0.property(
                PropertyId::$id,
                PropertyValue::String(Rc::from(value.as_ref())),
            );
            self
        }
    };
    ($method:ident, $id:ident, f64) => {
        pub fn $method(mut self, value: f64) -> Self {
            assert!(
                value.is_finite(),
                concat!(stringify!($id), " must be finite")
            );
            self.0 = self.0.property(PropertyId::$id, PropertyValue::F64(value));
            self
        }
    };
    ($method:ident, $id:ident, $ty:ty) => {
        pub fn $method(mut self, value: $ty) -> Self {
            self.0 = self.0.property(PropertyId::$id, value.property_value());
            self
        }
    };
}

macro_rules! event {
    ($method:ident, $id:ident) => {
        pub fn $method(mut self, callback: impl IntoUnitCallback) -> Self {
            self.0 = self.0.event(
                EventId::$id,
                EventValue::Unit(callback.into_unit_callback()),
            );
            self
        }
    };
    ($method:ident, $id:ident, $variant:ident, $ty:ty) => {
        pub fn $method(mut self, callback: impl IntoPayloadCallback<$ty>) -> Self {
            self.0 = self.0.event(
                EventId::$id,
                EventValue::$variant(callback.into_payload_callback()),
            );
            self
        }
    };
}

macro_rules! content {
    ($method:ident, $id:ident) => {
        pub fn $method(mut self, child: impl Into<View>) -> Self {
            self.0 = self.0.relation(
                RelationId::$id,
                RelationValue::One(Some(Rc::new(child.into().0))),
            );
            self
        }
    };
}

macro_rules! collection {
    ($method:ident, $keyed:ident, $id:ident) => {
        pub fn $method(mut self, children: impl IntoViews) -> Self {
            let children = children
                .into_visuals()
                .into_iter()
                .enumerate()
                .map(|(index, child)| child.0.positional_key(index))
                .collect();
            self.0 = self
                .0
                .relation(RelationId::$id, RelationValue::Many(Rc::new(children)));
            self
        }
        pub fn $keyed(mut self, children: impl IntoIterator<Item = KeyedView>) -> Self {
            let children = children.into_iter().map(|child| child.0.0).collect();
            self.0 = self
                .0
                .relation(RelationId::$id, RelationValue::Many(Rc::new(children)));
            self
        }
    };
}

impl NavigationView {
    enabled_methods!();
    property!(
        pane_display_mode,
        PaneDisplayMode,
        NavigationViewPaneDisplayMode
    );
    property!(
        is_pane_toggle_button_visible,
        IsPaneToggleButtonVisible,
        bool
    );
    property!(
        is_back_button_visible,
        IsBackButtonVisible,
        NavigationViewBackButtonVisible
    );
    property!(is_back_enabled, IsBackEnabled, bool);
    property!(is_pane_visible, IsPaneVisible, bool);
    property!(is_settings_visible, IsSettingsVisible, bool);
    property!(always_show_header, AlwaysShowHeader, bool);
    property!(pane_title, PaneTitle, str);
    property!(is_pane_open, IsPaneOpen, bool);
    pub fn open_pane_length(mut self, length: f64) -> Self {
        assert!(
            length.is_finite() && length >= 0.0,
            "OpenPaneLength must be finite and nonnegative"
        );
        self.0 = self
            .0
            .property(PropertyId::OpenPaneLength, PropertyValue::F64(length));
        self
    }
    content!(content, Content);
    content!(header, Header);
    content!(pane_custom_content, PaneCustomContent);
    content!(pane_header, PaneHeader);
    content!(pane_footer, PaneFooter);
    collection!(menu_items, keyed_menu_items, MenuItems);
    collection!(footer_menu_items, keyed_footer_menu_items, FooterMenuItems);
    event!(on_is_pane_open_changed, IsPaneOpenChanged, Bool, bool);
    event!(
        on_selected_tag_changed,
        SelectionChanged,
        Selection,
        Option<Rc<str>>
    );
    event!(
        on_display_mode_changed,
        DisplayModeChanged,
        NavigationViewDisplayMode,
        NavigationViewDisplayMode
    );
}

impl NavigationViewItem {
    property!(is_selected, IsSelected, bool);
    property!(selects_on_invoked, SelectsOnInvoked, bool);
    property!(is_expanded, IsExpanded, bool);
    property!(tag, Tag, str);
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.0 = self
            .0
            .property(PropertyId::Icon, PropertyValue::Icon(icon.into()));
        self
    }
    content!(content, Content);
    collection!(menu_items, keyed_menu_items, MenuItems);
}

impl ProgressRing {
    enabled_methods!();
    property!(minimum, Minimum, f64);
    property!(maximum, Maximum, f64);
    property!(value, Value, f64);
    property!(is_indeterminate, IsIndeterminate, bool);
    property!(is_active, IsActive, bool);
}

impl Sealed for NumberBox {}
impl ReferenceElement for NumberBox {}
impl NumberBox {
    enabled_methods!();
    reference_methods!(NumberBox);
    property!(minimum, Minimum, f64);
    property!(maximum, Maximum, f64);
    property!(small_change, SmallChange, f64);
    property!(
        spin_button_placement_mode,
        SpinButtonPlacementMode,
        NumberBoxSpinButtonPlacementMode
    );
    /// Use `None` for an empty editor. WinUI represents this as NaN.
    pub fn value(mut self, value: impl Into<Option<f64>>) -> Self {
        let value = value.into();
        assert!(
            value.is_none_or(f64::is_finite),
            "NumberBox.Value must be finite or None"
        );
        self.0 = self
            .0
            .property(PropertyId::Value, PropertyValue::OptionalF64(value));
        self
    }
    content!(header, Header);
    event!(on_value_changed, ValueChanged, OptionalF64, Option<f64>);
}

impl InfoBar {
    property!(title, Title, str);
    property!(message, Message, str);
    property!(severity, Severity, InfoBarSeverity);
    property!(is_open, IsOpen, bool);
    property!(is_closable, IsClosable, bool);
    content!(content, Content);
    event!(on_closed, Closed);
}

impl InfoBadge {
    /// Set a nonnegative count, or -1 for a dot.
    pub fn value(mut self, value: i32) -> Self {
        assert!(value >= -1, "InfoBadge.Value must be at least -1");
        self.0 = self
            .0
            .property(PropertyId::Value, PropertyValue::I32(value));
        self
    }
}

impl Expander {
    enabled_methods!();
    property!(is_expanded, IsExpanded, bool);
    property!(
        horizontal_content_alignment,
        HorizontalContentAlignment,
        HorizontalAlignment
    );

    /// Inset of the expanded content. The header has its own template padding.
    pub fn padding(mut self, padding: impl Into<Thickness>) -> Self {
        let padding = padding.into();
        assert!(
            padding.is_finite_non_negative(),
            "Expander.Padding requires finite_non_negative"
        );
        self.0 = self
            .0
            .property(PropertyId::Padding, PropertyValue::Thickness(padding));
        self
    }

    pub fn resource_overrides(mut self, overrides: ResourceOverrides) -> Self {
        self.0 = self.0.property(
            PropertyId::Resources,
            PropertyValue::ResourceOverrides(overrides),
        );
        self
    }
    content!(header, Header);
    content!(content, Content);
    event!(on_is_expanded_changed, IsExpandedChanged, Bool, bool);
}

impl ImageIcon {
    image_uri_methods!(
        source,
        source_optional,
        source_file,
        source_data,
        source_svg,
        Source
    );
}

macro_rules! string_items {
    () => {
        pub fn items_source(mut self, items: impl IntoIterator<Item = impl Into<Rc<str>>>) -> Self {
            self.0 = self.0.property(
                PropertyId::ItemsSource,
                PropertyValue::StringList(items.into_iter().map(Into::into).collect()),
            );
            self
        }
    };
}

macro_rules! indexed_selection {
    () => {
        pub fn selected_index(mut self, index: impl Into<Option<usize>>) -> Self {
            self.0 = self.0.property(
                PropertyId::SelectedIndex,
                PropertyValue::SelectionIndex(index.into()),
            );
            self
        }
        event!(
            on_selection_changed,
            SelectionChanged,
            SelectionIndex,
            Option<usize>
        );
    };
}

impl RadioButtons {
    enabled_methods!();
    string_items!();
    indexed_selection!();
    pub fn max_columns(mut self, count: i32) -> Self {
        assert!(count > 0, "RadioButtons.MaxColumns must be positive");
        self.0 = self
            .0
            .property(PropertyId::MaxColumns, PropertyValue::I32(count));
        self
    }
    content!(header, Header);
}

impl PipsPager {
    enabled_methods!();

    /// The fixed number of pages, or -1 for an unbounded pager.
    pub fn number_of_pages(mut self, count: i32) -> Self {
        assert!(count >= -1, "PipsPager.NumberOfPages must be at least -1");
        self.0 = self
            .0
            .property(PropertyId::NumberOfPages, PropertyValue::I32(count));
        self
    }

    pub fn max_visible_pips(mut self, count: i32) -> Self {
        assert!(count >= 0, "PipsPager.MaxVisiblePips cannot be negative");
        self.0 = self
            .0
            .property(PropertyId::MaxVisiblePips, PropertyValue::I32(count));
        self
    }

    pub fn selected_page_index(mut self, index: usize) -> Self {
        assert!(
            i32::try_from(index).is_ok(),
            "PipsPager.SelectedPageIndex exceeds i32"
        );
        self.0 = self.0.property(
            PropertyId::SelectedIndex,
            PropertyValue::SelectionIndex(Some(index)),
        );
        self
    }

    event!(
        on_selected_index_changed,
        SelectionChanged,
        SelectionIndex,
        Option<usize>
    );
}

impl BreadcrumbBar {
    string_items!();
    event!(on_item_clicked, ItemClicked, String, Rc<str>);
}

impl ItemsRepeater {
    /// Realize these views in native repeater containers, using positional keys.
    pub fn items(self, children: impl IntoViews) -> Self {
        self.keyed_items(
            children
                .into_visuals()
                .into_iter()
                .enumerate()
                .map(|(key, child)| keyed(key, child)),
        )
    }

    pub fn keyed_items(mut self, children: impl IntoIterator<Item = KeyedView>) -> Self {
        let items = children
            .into_iter()
            .enumerate()
            .map(|(index, child)| (child.0.0.relation_identity(index), child.0))
            .collect();
        self.0 = self
            .0
            .virtual_items(RelationId::Items, VirtualItems::Eager(Rc::new(items)));
        self
    }

    /// Build keyed rows on demand. Place the repeater inside a bounded ScrollViewer.
    pub fn virtual_source(mut self, source: VirtualSource) -> Self {
        self.0 = self
            .0
            .virtual_items(RelationId::Items, VirtualItems::Lazy(source));
        self
    }
}

impl TabView {
    property!(can_reorder_tabs, CanReorderTabs, bool);
    property!(is_add_tab_button_visible, IsAddTabButtonVisible, bool);
    indexed_selection!();
    collection!(tab_items, keyed_tab_items, TabItems);
    event!(on_add_tab_button_click, AddTabButtonClick);
    event!(on_close_requested, TabCloseRequested, Key, Key);
    event!(on_reordered, TabItemsChanged, Keys, Vec<Key>);
}

impl TabViewItem {
    property!(is_closable, IsClosable, bool);
    property!(header, Header, str);
    property!(tag, Tag, str);
    content!(content, Content);
}

impl TeachingTip {
    property!(title, Title, str);
    property!(subtitle, Subtitle, str);
    property!(is_open, IsOpen, bool);
    property!(is_light_dismiss_enabled, IsLightDismissEnabled, bool);
    property!(
        preferred_placement,
        PreferredPlacement,
        TeachingTipPlacementMode
    );
    property!(action_button_content, ActionButtonContent, str);
    property!(close_button_content, CloseButtonContent, str);
    event!(on_closed, Closed);
    event!(on_action_button_click, ActionButtonClick);
}
