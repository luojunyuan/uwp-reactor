use crate::declaration::Key;
use crate::xaml::UIElement;
use windows_core::EventRevoker;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeKind {
    TextBlock,
    Button,
    StackPanel,
    TextBox,
    CheckBox,
    ToggleSwitch,
    Slider,
    ProgressBar,
}

pub struct MountedNode {
    pub(crate) kind: NodeKind,
    pub(crate) key: Option<Key>,
    pub(crate) element: UIElement,
    pub(crate) children: Vec<MountedNode>,
    pub(crate) event_revokers: Vec<EventRegistration>,
}

/// An event revoker belongs to the UI object that registered it. The runtime owns all mounted
/// nodes and drops them during UI reconciliation. This wrapper carries the `Send` marker required
/// by the Windows application callback ABI.
pub(crate) struct EventRegistration {
    _revoker: EventRevoker,
}

impl From<EventRevoker> for EventRegistration {
    fn from(revoker: EventRevoker) -> Self {
        Self { _revoker: revoker }
    }
}

unsafe impl Send for EventRegistration {}

impl MountedNode {
    pub(crate) fn new(kind: NodeKind, key: Option<Key>, element: UIElement) -> Self {
        Self {
            kind,
            key,
            element,
            children: Vec::new(),
            event_revokers: Vec::new(),
        }
    }
}
