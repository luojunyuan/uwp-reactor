use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::component::{Callback, ComponentNode};

/// Stable identity used by component and view reconciliation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Key(String);

impl Key {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl From<&str> for Key {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for Key {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<u64> for Key {
    fn from(value: u64) -> Self {
        Self(value.to_string())
    }
}

impl From<u32> for Key {
    fn from(value: u32) -> Self {
        Self(value.to_string())
    }
}

impl From<usize> for Key {
    fn from(value: usize) -> Self {
        Self(value.to_string())
    }
}

#[derive(Clone)]
pub struct View(pub(crate) Node);

impl PartialEq for View {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Keyed {
                    key: left,
                    node: left_node,
                },
                Self::Keyed {
                    key: right,
                    node: right_node,
                },
            ) => left == right && left_node == right_node,
            (Self::Component(left), Self::Component(right)) => left.key == right.key,
            (
                Self::Provider {
                    id: left_id,
                    child: left_child,
                    ..
                },
                Self::Provider {
                    id: right_id,
                    child: right_child,
                    ..
                },
            ) => left_id == right_id && left_child == right_child,
            (
                Self::TextBlock {
                    text: left_text,
                    font_size: left_size,
                },
                Self::TextBlock {
                    text: right_text,
                    font_size: right_size,
                },
            ) => left_text == right_text && left_size == right_size,
            (
                Self::Button {
                    content: left_content,
                    is_enabled: left_enabled,
                    ..
                },
                Self::Button {
                    content: right_content,
                    is_enabled: right_enabled,
                    ..
                },
            ) => left_content == right_content && left_enabled == right_enabled,
            (
                Self::StackPanel {
                    orientation: left_orientation,
                    spacing: left_spacing,
                    children: left_children,
                },
                Self::StackPanel {
                    orientation: right_orientation,
                    spacing: right_spacing,
                    children: right_children,
                },
            ) => {
                left_orientation == right_orientation
                    && left_spacing == right_spacing
                    && left_children == right_children
            }
            (
                Self::TextBox {
                    text: left_text,
                    placeholder: left_placeholder,
                    ..
                },
                Self::TextBox {
                    text: right_text,
                    placeholder: right_placeholder,
                    ..
                },
            ) => left_text == right_text && left_placeholder == right_placeholder,
            (
                Self::CheckBox {
                    content: left_content,
                    is_checked: left_checked,
                    ..
                },
                Self::CheckBox {
                    content: right_content,
                    is_checked: right_checked,
                    ..
                },
            ) => left_content == right_content && left_checked == right_checked,
            (
                Self::ToggleSwitch {
                    header: left_header,
                    is_on: left_on,
                    ..
                },
                Self::ToggleSwitch {
                    header: right_header,
                    is_on: right_on,
                    ..
                },
            ) => left_header == right_header && left_on == right_on,
            (
                Self::Slider {
                    minimum: left_minimum,
                    maximum: left_maximum,
                    step_frequency: left_step,
                    value: left_value,
                    ..
                },
                Self::Slider {
                    minimum: right_minimum,
                    maximum: right_maximum,
                    step_frequency: right_step,
                    value: right_value,
                    ..
                },
            ) => {
                left_minimum == right_minimum
                    && left_maximum == right_maximum
                    && left_step == right_step
                    && left_value == right_value
            }
            (
                Self::ProgressBar {
                    minimum: left_minimum,
                    maximum: left_maximum,
                    value: left_value,
                },
                Self::ProgressBar {
                    minimum: right_minimum,
                    maximum: right_maximum,
                    value: right_value,
                },
            ) => {
                left_minimum == right_minimum
                    && left_maximum == right_maximum
                    && left_value == right_value
            }
            _ => false,
        }
    }
}

#[derive(Clone)]
pub(crate) enum Node {
    Keyed {
        key: Key,
        node: Box<Node>,
    },
    Component(ComponentNode),
    Provider {
        id: u64,
        value: Arc<dyn Any + Send + Sync>,
        child: Box<Node>,
    },
    TextBlock {
        text: String,
        font_size: f64,
    },
    Button {
        content: String,
        is_enabled: bool,
        on_click: Option<Callback<()>>,
    },
    StackPanel {
        orientation: crate::controls::Orientation,
        spacing: f64,
        children: Vec<View>,
    },
    TextBox {
        text: String,
        placeholder: String,
        on_text_changed: Option<Callback<String>>,
    },
    CheckBox {
        content: String,
        is_checked: bool,
        on_checked_changed: Option<Callback<bool>>,
    },
    ToggleSwitch {
        header: String,
        is_on: bool,
        on_toggled: Option<Callback<bool>>,
    },
    Slider {
        minimum: f64,
        maximum: f64,
        step_frequency: f64,
        value: f64,
        on_value_changed: Option<Callback<f64>>,
    },
    ProgressBar {
        minimum: f64,
        maximum: f64,
        value: f64,
    },
}

impl View {
    pub fn text(text: impl Into<String>) -> Self {
        Self(Node::TextBlock {
            text: text.into(),
            font_size: 14.0,
        })
    }

    pub(crate) fn key(&self) -> Option<&Key> {
        match &self.0 {
            Node::Keyed { key, .. } => Some(key),
            _ => None,
        }
    }
}

impl From<String> for View {
    fn from(value: String) -> Self {
        Self::text(value)
    }
}

impl From<&str> for View {
    fn from(value: &str) -> Self {
        Self::text(value)
    }
}

impl From<ComponentNode> for View {
    fn from(value: ComponentNode) -> Self {
        Self(Node::Component(value))
    }
}

/// A view carrying an explicit reconciliation key.
#[derive(Clone)]
pub struct KeyedView(View);

impl KeyedView {
    pub fn new(key: impl Into<Key>, view: impl Into<View>) -> Self {
        keyed(key, view)
    }

    pub(crate) fn view(self) -> View {
        self.0
    }
}

impl From<KeyedView> for View {
    fn from(value: KeyedView) -> Self {
        value.view()
    }
}

pub fn keyed(key: impl Into<Key>, view: impl Into<View>) -> KeyedView {
    let view = view.into();
    KeyedView(View(Node::Keyed {
        key: key.into(),
        node: Box::new(view.0),
    }))
}

pub trait IntoViews {
    fn into_views(self) -> Vec<View>;
}

impl<I, V> IntoViews for I
where
    I: IntoIterator<Item = V>,
    V: Into<View>,
{
    fn into_views(self) -> Vec<View> {
        self.into_iter().map(Into::into).collect()
    }
}
