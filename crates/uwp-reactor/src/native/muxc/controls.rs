use super::*;
use crate::muxc::Kind;
use native::Microsoft::UI::Xaml::Controls as mux;

#[path = "events.rs"]
mod events;
#[path = "properties.rs"]
mod properties;

pub(super) use properties::{box_enum, dependency_property};

pub(super) struct Control {
    pub(super) kind: Kind,
    pub(super) element: native::UIElement,
    subscriptions: Vec<events::Subscription>,
    open_changed: Option<GeneratedRevoker>,
}

impl Control {
    pub(super) fn new(
        kind: Kind,
        object: ObjectId,
        queue: &Rc<NativeEventQueue>,
    ) -> Result<Self, WinUiError> {
        let resources = crate::native::muxc::local_resources()?;
        let element: native::UIElement = match kind {
            Kind::NavigationView => mux::NavigationView::new()?.cast()?,
            Kind::NavigationViewItem => mux::NavigationViewItem::new()?.cast()?,
            Kind::ProgressRing => mux::ProgressRing::new()?.cast()?,
            Kind::NumberBox => mux::NumberBox::new()?.cast()?,
            Kind::InfoBadge => mux::InfoBadge::new()?.cast()?,
            Kind::InfoBar => mux::InfoBar::new()?.cast()?,
            Kind::Expander => mux::Expander::new()?.cast()?,
            Kind::ImageIcon => mux::ImageIcon::new()?.cast()?,
            Kind::RadioButtons => mux::RadioButtons::new()?.cast()?,
            Kind::PipsPager => mux::PipsPager::new()?.cast()?,
            Kind::BreadcrumbBar => mux::BreadcrumbBar::new()?.cast()?,
            Kind::ItemsRepeater => mux::ItemsRepeater::new()?.cast()?,
            Kind::TabView => mux::TabView::new()?.cast()?,
            Kind::TabViewItem => mux::TabViewItem::new()?.cast()?,
            Kind::TeachingTip => mux::TeachingTip::new()?.cast()?,
        };
        if let Some(resources) = resources {
            element
                .cast::<native::IFrameworkElement>()?
                .Resources()?
                .MergedDictionaries()?
                .InsertAt(0, &resources)?;
        }
        let mut control = Self {
            kind,
            element,
            subscriptions: Vec::new(),
            open_changed: None,
        };
        control.subscribe(object, queue)?;
        Ok(control)
    }

    pub(super) fn collection(
        &self,
        relation: RelationId,
    ) -> Option<Result<GeneratedCollection, WinUiError>> {
        let items = match (self.kind, relation) {
            (Kind::NavigationView, RelationId::MenuItems) => self
                .element
                .cast::<mux::INavigationView>()
                .and_then(|nav| nav.MenuItems()),
            (Kind::NavigationView, RelationId::FooterMenuItems) => self
                .element
                .cast::<mux::INavigationView>()
                .and_then(|nav| nav.FooterMenuItems()),
            (Kind::NavigationViewItem, RelationId::MenuItems) => self
                .element
                .cast::<mux::INavigationViewItem2>()
                .and_then(|item| item.MenuItems()),
            (Kind::TabView, RelationId::TabItems) => self
                .element
                .cast::<mux::ITabView>()
                .and_then(|tabs| tabs.TabItems()),
            _ => return None,
        };
        Some(
            items
                .map(GeneratedCollection::Inspectable)
                .map_err(Into::into),
        )
    }

    pub(super) fn set_content(
        &self,
        relation: RelationId,
        child: Option<&native::UIElement>,
    ) -> Option<Result<(), WinUiError>> {
        let content = child.cloned().map(IInspectable::from);
        let content = content.as_ref();
        let result = match (self.kind, relation) {
            (
                Kind::NavigationView
                | Kind::NavigationViewItem
                | Kind::TabViewItem
                | Kind::Expander,
                RelationId::Content,
            ) => self
                .element
                .cast::<native::IContentControl>()
                .and_then(|control| control.SetContent(content)),
            (Kind::InfoBar, RelationId::Content) => self
                .element
                .cast::<mux::IInfoBar>()
                .and_then(|bar| bar.SetContent(content)),
            (Kind::NavigationView, RelationId::Header) => self
                .element
                .cast::<mux::INavigationView>()
                .and_then(|nav| nav.SetHeader(content)),
            (Kind::NavigationView, RelationId::PaneFooter) => self
                .element
                .cast::<mux::INavigationView>()
                .and_then(|nav| nav.SetPaneFooter(child)),
            (Kind::NavigationView, RelationId::PaneHeader) => self
                .element
                .cast::<mux::INavigationView2>()
                .and_then(|nav| nav.SetPaneHeader(child)),
            (Kind::NavigationView, RelationId::PaneCustomContent) => self
                .element
                .cast::<mux::INavigationView2>()
                .and_then(|nav| nav.SetPaneCustomContent(child)),
            (Kind::NumberBox, RelationId::Header) => self
                .element
                .cast::<mux::INumberBox>()
                .and_then(|editor| editor.SetHeader(content)),
            (Kind::Expander, RelationId::Header) => self
                .element
                .cast::<mux::IExpander>()
                .and_then(|expander| expander.SetHeader(content)),
            (Kind::RadioButtons, RelationId::Header) => self
                .element
                .cast::<mux::IRadioButtons>()
                .and_then(|group| group.SetHeader(content)),
            _ => return None,
        };
        Some(result.map_err(Into::into))
    }

    pub(super) fn selected_item(&self) -> Result<Option<IInspectable>, WinUiError> {
        match self.element.cast::<mux::INavigationView>()?.SelectedItem() {
            Ok(item) => Ok(Some(item)),
            Err(error) if error.code().is_ok() => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub(super) fn set_selected_item(&self, item: Option<&IInspectable>) -> Result<(), WinUiError> {
        Ok(self
            .element
            .cast::<mux::INavigationView>()?
            .SetSelectedItem(item)?)
    }

    pub(super) fn is_selected(&self) -> Result<bool, WinUiError> {
        Ok(self
            .element
            .cast::<mux::INavigationViewItemBase2>()?
            .IsSelected()?)
    }

    pub(super) fn set_icon(&self, value: Option<&PropertyValue>) -> Result<(), WinUiError> {
        let icon = match value {
            Some(PropertyValue::Icon(icon)) => Some(icon_element(icon)?),
            None => None,
            _ => unreachable!("validated navigation icon"),
        };
        Ok(self
            .element
            .cast::<mux::INavigationViewItem>()?
            .SetIcon(icon.as_ref())?)
    }

    pub(super) fn set_image(&self, source: &native::ImageSource) -> Result<(), WinUiError> {
        Ok(self.element.cast::<mux::IImageIcon>()?.SetSource(source)?)
    }
}
