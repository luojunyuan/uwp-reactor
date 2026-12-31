use super::*;

// Attached properties and IsEnabled are handled by the shared UWP table.
pub(in crate::native::xaml) fn dependency_property(
    kind: Kind,
    property: PropertyId,
) -> Option<(DependencyPropertyGetter, Conversion)> {
    use Conversion as C;
    use PropertyId as P;
    Some(match (kind, property) {
        (Kind::NavigationViewItem, P::IsSelected) => {
            (mux::NavigationViewItemBase::IsSelectedProperty, C::Value)
        }
        (Kind::NavigationViewItem | Kind::TabViewItem, P::Tag) => {
            (native::FrameworkElement::TagProperty, C::Value)
        }
        (Kind::Expander, P::Padding) => (native::Control::PaddingProperty, C::Value),
        (Kind::Expander, P::HorizontalContentAlignment) => (
            native::Control::HorizontalContentAlignmentProperty,
            C::Value,
        ),
        (Kind::NavigationView, P::PaneDisplayMode) => {
            (mux::NavigationView::PaneDisplayModeProperty, C::MuxcEnum)
        }
        (Kind::NavigationView, P::IsPaneToggleButtonVisible) => (
            mux::NavigationView::IsPaneToggleButtonVisibleProperty,
            C::Value,
        ),
        (Kind::NavigationView, P::IsBackButtonVisible) => (
            mux::NavigationView::IsBackButtonVisibleProperty,
            C::MuxcEnum,
        ),
        (Kind::NavigationView, P::IsBackEnabled) => {
            (mux::NavigationView::IsBackEnabledProperty, C::Value)
        }
        (Kind::NavigationView, P::IsPaneVisible) => {
            (mux::NavigationView::IsPaneVisibleProperty, C::Value)
        }
        (Kind::NavigationView, P::IsSettingsVisible) => {
            (mux::NavigationView::IsSettingsVisibleProperty, C::Value)
        }
        (Kind::NavigationView, P::AlwaysShowHeader) => {
            (mux::NavigationView::AlwaysShowHeaderProperty, C::Value)
        }
        (Kind::NavigationView, P::PaneTitle) => (mux::NavigationView::PaneTitleProperty, C::Value),
        (Kind::NavigationView, P::OpenPaneLength) => {
            (mux::NavigationView::OpenPaneLengthProperty, C::Value)
        }
        (Kind::NavigationView, P::IsPaneOpen) => {
            (mux::NavigationView::IsPaneOpenProperty, C::Value)
        }
        (Kind::NavigationViewItem, P::SelectsOnInvoked) => {
            (mux::NavigationViewItem::SelectsOnInvokedProperty, C::Value)
        }
        (Kind::NavigationViewItem, P::IsExpanded) => {
            (mux::NavigationViewItem::IsExpandedProperty, C::Value)
        }
        (Kind::ProgressRing, P::Minimum) => (mux::ProgressRing::MinimumProperty, C::Value),
        (Kind::ProgressRing, P::Maximum) => (mux::ProgressRing::MaximumProperty, C::Value),
        (Kind::ProgressRing, P::Value) => (mux::ProgressRing::ValueProperty, C::Value),
        (Kind::ProgressRing, P::IsIndeterminate) => {
            (mux::ProgressRing::IsIndeterminateProperty, C::Value)
        }
        (Kind::ProgressRing, P::IsActive) => (mux::ProgressRing::IsActiveProperty, C::Value),
        (Kind::NumberBox, P::Minimum) => (mux::NumberBox::MinimumProperty, C::Value),
        (Kind::NumberBox, P::Maximum) => (mux::NumberBox::MaximumProperty, C::Value),
        (Kind::NumberBox, P::Value) => (mux::NumberBox::ValueProperty, C::NumberBox),
        (Kind::NumberBox, P::SmallChange) => (mux::NumberBox::SmallChangeProperty, C::Value),
        (Kind::NumberBox, P::SpinButtonPlacementMode) => {
            (mux::NumberBox::SpinButtonPlacementModeProperty, C::MuxcEnum)
        }
        (Kind::InfoBar, P::Title) => (mux::InfoBar::TitleProperty, C::Value),
        (Kind::InfoBar, P::Message) => (mux::InfoBar::MessageProperty, C::Value),
        (Kind::InfoBar, P::Severity) => (mux::InfoBar::SeverityProperty, C::MuxcEnum),
        (Kind::InfoBar, P::IsOpen) => (mux::InfoBar::IsOpenProperty, C::Value),
        (Kind::InfoBar, P::IsClosable) => (mux::InfoBar::IsClosableProperty, C::Value),
        (Kind::InfoBadge, P::Value) => (mux::InfoBadge::ValueProperty, C::Value),
        (Kind::Expander, P::IsExpanded) => (mux::Expander::IsExpandedProperty, C::Value),
        (Kind::ImageIcon, P::Source) => (mux::ImageIcon::SourceProperty, C::Value),
        (Kind::RadioButtons, P::ItemsSource) => (mux::RadioButtons::ItemsSourceProperty, C::Value),
        (Kind::RadioButtons, P::SelectedIndex) => {
            (mux::RadioButtons::SelectedIndexProperty, C::Value)
        }
        (Kind::RadioButtons, P::MaxColumns) => (mux::RadioButtons::MaxColumnsProperty, C::Value),
        (Kind::PipsPager, P::NumberOfPages) => (mux::PipsPager::NumberOfPagesProperty, C::Value),
        (Kind::PipsPager, P::MaxVisiblePips) => (mux::PipsPager::MaxVisiblePipsProperty, C::Value),
        (Kind::PipsPager, P::SelectedIndex) => {
            (mux::PipsPager::SelectedPageIndexProperty, C::Value)
        }
        (Kind::BreadcrumbBar, P::ItemsSource) => {
            (mux::BreadcrumbBar::ItemsSourceProperty, C::Value)
        }
        (Kind::TabView, P::CanReorderTabs) => (mux::TabView::CanReorderTabsProperty, C::Value),
        (Kind::TabView, P::IsAddTabButtonVisible) => {
            (mux::TabView::IsAddTabButtonVisibleProperty, C::Value)
        }
        (Kind::TabView, P::SelectedIndex) => (mux::TabView::SelectedIndexProperty, C::Value),
        (Kind::TabViewItem, P::IsClosable) => (mux::TabViewItem::IsClosableProperty, C::Value),
        (Kind::TabViewItem, P::Header) => (mux::TabViewItem::HeaderProperty, C::Value),
        (Kind::TeachingTip, P::Title) => (mux::TeachingTip::TitleProperty, C::Value),
        (Kind::TeachingTip, P::Subtitle) => (mux::TeachingTip::SubtitleProperty, C::Value),
        (Kind::TeachingTip, P::IsOpen) => (mux::TeachingTip::IsOpenProperty, C::Value),
        (Kind::TeachingTip, P::IsLightDismissEnabled) => {
            (mux::TeachingTip::IsLightDismissEnabledProperty, C::Value)
        }
        (Kind::TeachingTip, P::PreferredPlacement) => {
            (mux::TeachingTip::PreferredPlacementProperty, C::MuxcEnum)
        }
        (Kind::TeachingTip, P::ActionButtonContent) => {
            (mux::TeachingTip::ActionButtonContentProperty, C::Value)
        }
        (Kind::TeachingTip, P::CloseButtonContent) => {
            (mux::TeachingTip::CloseButtonContentProperty, C::Value)
        }
        _ => return None,
    })
}

// Even when variant names coincide, the two NavigationView families have
// different WinRT enum signatures. Box the type expected by the target DP.
pub(in crate::native::xaml) fn box_enum(kind: &str, variant: &str) -> IInspectable {
    macro_rules! boxed {
        ($ty:ident, $($variant:ident),+) => {
            windows_reference::IReference::from(match variant {
                $(stringify!($variant) => mux::$ty::$variant,)+
                _ => unreachable!("validated WinUI enum variant"),
            }).into()
        };
    }
    match kind {
        "NavigationViewPaneDisplayMode" => boxed!(
            NavigationViewPaneDisplayMode,
            Auto,
            Left,
            Top,
            LeftCompact,
            LeftMinimal
        ),
        "NavigationViewBackButtonVisible" => {
            boxed!(NavigationViewBackButtonVisible, Collapsed, Visible, Auto)
        }
        "NumberBoxSpinButtonPlacementMode" => {
            boxed!(NumberBoxSpinButtonPlacementMode, Hidden, Compact, Inline)
        }
        "InfoBarSeverity" => boxed!(InfoBarSeverity, Informational, Success, Warning, Error),
        "TeachingTipPlacementMode" => boxed!(
            TeachingTipPlacementMode,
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
            Center
        ),
        _ => unreachable!("validated WinUI enum"),
    }
}
