use super::*;

macro_rules! properties {
    ($($id:ident => $value:expr),* $(,)?) => {
        &[$(PropertyContract { id: PropertyId::$id, value: $value }),*]
    };
}

macro_rules! events {
    ($($id:ident => $value:ident),* $(,)?) => {
        &[$(EventContract { id: EventId::$id, value: ValueType::$value }),*]
    };
}

impl Kind {
    // The declaration sorts writes in this order. In particular a range must
    // precede its value, and a popup's content must precede IsOpen.
    pub(crate) fn properties(self) -> &'static [PropertyContract] {
        use ValueType as V;
        match self {
            Self::NavigationView => properties![
                PaneDisplayMode => V::Enum {
                    kind: "NavigationViewPaneDisplayMode",
                    variants: &["Auto", "Left", "Top", "LeftCompact", "LeftMinimal"],
                },
                IsPaneToggleButtonVisible => V::Bool,
                IsBackButtonVisible => V::Enum {
                    kind: "NavigationViewBackButtonVisible",
                    variants: &["Collapsed", "Visible", "Auto"],
                },
                IsBackEnabled => V::Bool,
                IsPaneVisible => V::Bool,
                IsSettingsVisible => V::Bool,
                AlwaysShowHeader => V::Bool,
                PaneTitle => V::String,
                OpenPaneLength => V::F64,
                IsPaneOpen => V::Bool,
                IsEnabled => V::Bool,
            ],
            Self::NavigationViewItem => properties![
                IsSelected => V::Bool, SelectsOnInvoked => V::Bool, IsExpanded => V::Bool,
                Tag => V::String, Icon => V::Icon,
            ],
            Self::ProgressRing => properties![
                Minimum => V::F64, Maximum => V::F64, Value => V::F64,
                IsIndeterminate => V::Bool, IsActive => V::Bool, IsEnabled => V::Bool,
            ],
            Self::NumberBox => properties![
                Minimum => V::F64, Maximum => V::F64, Value => V::OptionalF64,
                SmallChange => V::F64, SpinButtonPlacementMode => NumberBoxSpinButtonPlacementMode::TYPE,
                IsEnabled => V::Bool,
            ],
            Self::InfoBadge => properties![Value => V::I32],
            Self::InfoBar => properties![
                Title => V::String, Message => V::String, Severity => InfoBarSeverity::TYPE,
                IsClosable => V::Bool, IsOpen => V::Bool,
            ],
            Self::Expander => properties![
                IsEnabled => V::Bool,
                IsExpanded => V::Bool,
                Padding => V::Thickness,
                HorizontalContentAlignment => V::Enum {
                    kind: "HorizontalAlignment",
                    variants: &["Left", "Center", "Right", "Stretch"],
                },
                Resources => V::ResourceOverrides,
            ],
            Self::ImageIcon => properties![Source => V::ImageSource],
            Self::PipsPager => properties![
                NumberOfPages => V::I32, MaxVisiblePips => V::I32, SelectedIndex => V::SelectionIndex,
                IsEnabled => V::Bool,
            ],
            Self::RadioButtons => properties![
                MaxColumns => V::I32, ItemsSource => V::StringList, SelectedIndex => V::SelectionIndex,
                IsEnabled => V::Bool,
            ],
            Self::BreadcrumbBar => properties![ItemsSource => V::StringList],
            Self::ItemsRepeater => &[],
            Self::TabView => properties![
                CanReorderTabs => V::Bool, IsAddTabButtonVisible => V::Bool, SelectedIndex => V::SelectionIndex,
            ],
            Self::TabViewItem => {
                properties![IsClosable => V::Bool, Header => V::String, Tag => V::String]
            }
            Self::TeachingTip => properties![
                Title => V::String, Subtitle => V::String, IsLightDismissEnabled => V::Bool,
                PreferredPlacement => TeachingTipPlacementMode::TYPE, ActionButtonContent => V::String,
                CloseButtonContent => V::String, IsOpen => V::Bool,
            ],
        }
    }

    pub(crate) fn events(self) -> &'static [EventContract] {
        match self {
            Self::NavigationView => events![
                IsPaneOpenChanged => Bool, SelectionChanged => Selection, DisplayModeChanged => NavigationViewDisplayMode,
            ],
            Self::NumberBox => events![ValueChanged => OptionalF64],
            Self::InfoBar => events![Closed => Unit],
            Self::Expander => events![IsExpandedChanged => Bool],
            Self::RadioButtons | Self::PipsPager => events![SelectionChanged => SelectionIndex],
            Self::BreadcrumbBar => events![ItemClicked => String],
            Self::TabView => events![
                AddTabButtonClick => Unit, SelectionChanged => SelectionIndex, TabCloseRequested => Key, TabItemsChanged => Keys,
            ],
            Self::TeachingTip => events![ActionButtonClick => Unit, Closed => Unit],
            _ => &[],
        }
    }

    pub(crate) fn relations(self) -> &'static [RelationContract] {
        use RelationId as R;
        const fn one(id: RelationId) -> RelationContract {
            RelationContract {
                id,
                child: ObjectCategory::Visual,
                allowed_objects: &[],
                cardinality: Cardinality::One,
                identity: Identity::Positional,
                realization: Realization::Owned,
            }
        }
        const fn many(id: RelationId) -> RelationContract {
            RelationContract {
                cardinality: Cardinality::Many,
                identity: Identity::Keyed,
                ..one(id)
            }
        }
        match self {
            Self::NavigationView => {
                const {
                    &[
                        one(R::Content),
                        one(R::Header),
                        one(R::PaneCustomContent),
                        one(R::PaneHeader),
                        one(R::PaneFooter),
                        many(R::MenuItems),
                        many(R::FooterMenuItems),
                    ]
                }
            }
            Self::NavigationViewItem => const { &[one(R::Content), many(R::MenuItems)] },
            Self::NumberBox | Self::RadioButtons => const { &[one(R::Header)] },
            Self::Expander => const { &[one(R::Header), one(R::Content)] },
            Self::InfoBar | Self::TabViewItem => const { &[one(R::Content)] },
            Self::ItemsRepeater => {
                const {
                    &[RelationContract {
                        realization: Realization::Container,
                        ..many(R::Items)
                    }]
                }
            }
            Self::TabView => {
                const {
                    &[RelationContract {
                        allowed_objects: &[ObjectType::Muxc(Kind::TabViewItem)],
                        ..many(R::TabItems)
                    }]
                }
            }
            _ => &[],
        }
    }

    pub(crate) fn selection(self) -> Option<SelectionContract> {
        (self == Self::NavigationView).then_some(SelectionContract {
            relations: &[RelationId::MenuItems, RelationId::FooterMenuItems],
            item: ObjectType::Muxc(Self::NavigationViewItem),
            selected_property: PropertyId::IsSelected,
            event: EventId::SelectionChanged,
            payload_property: PropertyId::Tag,
        })
    }

    pub(crate) fn index(self) -> Option<IndexContract> {
        Some(IndexContract {
            property: PropertyId::SelectedIndex,
            items: match self {
                Self::RadioButtons => IndexItems::Property(PropertyId::ItemsSource),
                Self::TabView => IndexItems::Relation(RelationId::TabItems),
                _ => return None,
            },
            requires_selection: false,
            realize_items: self == Self::RadioButtons,
            event: EventId::SelectionChanged,
        })
    }

    pub(crate) fn coerced_property(self, id: PropertyId) -> Option<PropertyId> {
        match (self, id) {
            (Self::PipsPager, PropertyId::NumberOfPages) => Some(PropertyId::SelectedIndex),
            (Self::NumberBox | Self::ProgressRing, PropertyId::Minimum | PropertyId::Maximum) => {
                Some(PropertyId::Value)
            }
            _ => None,
        }
    }

    pub(crate) fn controlled_event(self, id: PropertyId) -> Option<EventId> {
        match (self, id) {
            (Self::NumberBox, PropertyId::Value) => Some(EventId::ValueChanged),
            (Self::Expander, PropertyId::IsExpanded) => Some(EventId::IsExpandedChanged),
            (Self::NavigationView, PropertyId::IsPaneOpen) => Some(EventId::IsPaneOpenChanged),
            (Self::RadioButtons | Self::TabView | Self::PipsPager, PropertyId::SelectedIndex) => {
                Some(EventId::SelectionChanged)
            }
            _ => None,
        }
    }
}
