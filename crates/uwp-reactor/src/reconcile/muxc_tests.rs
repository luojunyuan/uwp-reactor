use super::*;
use crate::muxc::{self, Kind};
use crate::tests::assert_panics;

// Plan against the real retained graph without activating XAML on a test thread.
fn plan(graph: &mut RetainedGraph, view: impl Into<View>) -> Vec<Mutation> {
    let declaration = view.into().0.object();
    DeclarationValidator::default().validate(&declaration);
    let mut mutations = Vec::new();
    let mut planner = Planner {
        retained: graph,
        mutations: &mut mutations,
        references: &mut Vec::new(),
        virtual_refreshes: Some(&mut Vec::new()),
    };
    graph.root = Some(match planner.retained.root {
        Some(root) => planner.reconcile_object(root, &declaration),
        None => planner.mount(&declaration),
    });
    mutations
}

#[test]
fn winui_controls_extend_the_system_contracts_without_aliasing_them() {
    assert_eq!(ALL_OBJECT_TYPES.len(), 65);
    assert_eq!(Kind::ALL.len(), 15);
    for &control in Kind::ALL {
        let kind = ObjectType::Muxc(control);
        assert!(!ALL_OBJECT_TYPES.contains(&kind));
        let properties = property_contracts(kind);
        assert!(
            properties.windows(2).all(|pair| {
                property_order(kind, pair[0].id) < property_order(kind, pair[1].id)
            })
        );
        for property in control.properties() {
            assert!(properties.contains(property), "{kind:?} {property:?}");
        }
        for id in [
            PropertyId::Width,
            PropertyId::Margin,
            PropertyId::GridColumn,
        ] {
            assert!(property_contract(kind, id).is_some());
        }
    }
    assert_eq!(
        muxc::ControlsResourcesVersion::default(),
        muxc::ControlsResourcesVersion::System
    );
}

#[test]
fn same_key_different_control_family_rebuilds_only_the_changed_child() {
    let mixed = |ring: View| {
        Grid::new().keyed_children([
            keyed("switch", ring),
            keyed("system", NavigationView::new()),
            keyed("mux", muxc::NavigationView::new()),
        ])
    };
    let mut graph = RetainedGraph::default();
    plan(&mut graph, mixed(ProgressRing::new().into()));
    let root = graph.root().unwrap();
    let previous = graph.children(root, RelationId::Children).unwrap().to_vec();
    let changes = plan(&mut graph, mixed(muxc::ProgressRing::new().into()));
    let next = graph.children(root, RelationId::Children).unwrap();
    assert_ne!(next[0], previous[0]);
    assert_eq!(next[1..], previous[1..]);
    assert_eq!(graph.kind(previous[0]), None);
    assert_eq!(
        graph.kind(next[0]),
        Some(ObjectType::Muxc(Kind::ProgressRing))
    );
    assert_eq!(graph.kind(next[1]), Some(ObjectType::NavigationView));
    assert_eq!(
        graph.kind(next[2]),
        Some(ObjectType::Muxc(Kind::NavigationView))
    );
    assert_eq!(
        changes
            .iter()
            .filter(|m| matches!(m, Mutation::Create { .. }))
            .count(),
        1
    );
    assert!(plan(&mut graph, mixed(muxc::ProgressRing::new().into())).is_empty());
}

#[test]
fn number_box_empty_value_is_distinct_from_clearing_the_dependency_property() {
    let mut graph = RetainedGraph::default();
    let editor = |min| muxc::NumberBox::new().value(None).maximum(30.).minimum(min);
    plan(&mut graph, editor(0.));
    let object = graph.root().unwrap();
    let mutations = plan(&mut graph, editor(5.));
    let [Mutation::SetProperties { set, clear, .. }] = &mutations[..] else {
        panic!("{mutations:?}")
    };
    assert!(clear.is_empty());
    assert_eq!(
        set.iter().map(|p| p.id).collect::<Vec<_>>(),
        [PropertyId::Minimum, PropertyId::Value]
    );
    assert_eq!(set[1].value, PropertyValue::OptionalF64(None));
    assert_eq!(
        reporting_event(graph.kind(object).unwrap(), PropertyId::Maximum),
        Some(EventId::ValueChanged)
    );
    let observed = |value| Observation::SetProperty {
        object,
        property: Property {
            id: PropertyId::Value,
            value: PropertyValue::OptionalF64(value),
        },
    };
    assert!(!graph.apply_observation(observed(None), false));
    assert!(graph.apply_observation(observed(Some(8.)), false));
    let changes = plan(&mut graph, muxc::NumberBox::new());
    assert!(changes.iter().any(|m| matches!(m,
        Mutation::SetProperties { set, clear, .. } if set.is_empty() && clear.contains(&PropertyId::Value)
    )));
}

#[test]
fn pager_reapplies_its_controlled_index_when_page_count_changes() {
    let pager = |pages, index| {
        muxc::PipsPager::new()
            .selected_page_index(index)
            .number_of_pages(pages)
            .max_visible_pips(3)
    };
    let mut graph = RetainedGraph::default();
    plan(&mut graph, pager(3, 1));
    let object = graph.root().unwrap();
    let mutations = plan(&mut graph, pager(2, 1));
    let [Mutation::SetProperties { set, clear, .. }] = &mutations[..] else {
        panic!("{mutations:?}")
    };
    assert!(clear.is_empty());
    assert_eq!(
        set.iter().map(|p| p.id).collect::<Vec<_>>(),
        [PropertyId::NumberOfPages, PropertyId::SelectedIndex]
    );
    assert_eq!(
        reporting_event(graph.kind(object).unwrap(), PropertyId::SelectedIndex),
        Some(EventId::SelectionChanged)
    );
    let report = Observation::SetProperty {
        object,
        property: Property {
            id: PropertyId::SelectedIndex,
            value: PropertyValue::SelectionIndex(Some(0)),
        },
    };
    assert!(graph.apply_observation(report.clone(), false));
    // The owner accepts the new page before the native property echo.
    assert!(plan(&mut graph, pager(2, 0)).is_empty());
    assert!(!graph.apply_observation(report, false));
    assert_panics("NumberOfPages", || {
        muxc::PipsPager::new().number_of_pages(-2);
    });
    assert_panics("MaxVisiblePips", || {
        muxc::PipsPager::new().max_visible_pips(-1);
    });
    assert_panics("SelectedPageIndex", || {
        muxc::PipsPager::new().selected_page_index(usize::MAX);
    });
}

#[test]
fn disabling_an_expander_and_changing_padding_retains_uncontrolled_content() {
    let mut graph = RetainedGraph::default();
    let group = || {
        muxc::Expander::new()
            .header("Group")
            .content(TextBox::new())
    };
    plan(&mut graph, group());
    let root = graph.root().unwrap();
    let changes = plan(&mut graph, group().is_enabled(false).padding(0.0));
    let [Mutation::SetProperties { object, set, clear }] = &changes[..] else {
        panic!("{changes:?}");
    };
    assert_eq!(*object, root);
    assert!(clear.is_empty());
    assert_eq!(set.len(), 2);
    assert_eq!(set[0].id, PropertyId::IsEnabled);
    assert_eq!(set[0].value, PropertyValue::Bool(false));
    assert_eq!(set[1].id, PropertyId::Padding);
    assert_eq!(
        set[1].value,
        PropertyValue::Thickness(Thickness::uniform(0.0))
    );
    assert_panics("Expander.Padding", || {
        muxc::Expander::new().padding(-1.0);
    });
}

#[test]
fn feedback_controls_validate_and_clear_local_resources_without_recreating_content() {
    let reference = ElementRef::<muxc::NumberBox>::new();
    let feedback = || {
        muxc::Expander::new()
            .header("Settings")
            .horizontal_content_alignment(HorizontalAlignment::Stretch)
            .is_expanded(true)
            .content(
                StackPanel::new().children((
                    muxc::NumberBox::new()
                        .element_ref(&reference)
                        .header("Unread")
                        .spin_button_placement_mode(muxc::NumberBoxSpinButtonPlacementMode::Compact)
                        .small_change(2.0)
                        .value(3.0),
                    muxc::ImageIcon::new()
                        .source("ms-appx:///icon.png")
                        .unwrap(),
                    muxc::InfoBar::new()
                        .severity(muxc::InfoBarSeverity::Warning)
                        .is_open(true)
                        .content(muxc::InfoBadge::new().value(3)),
                    muxc::TeachingTip::new()
                        .preferred_placement(muxc::TeachingTipPlacementMode::BottomRight)
                        .title("Unread")
                        .is_open(false),
                )),
            )
    };
    let mut graph = RetainedGraph::default();
    let overrides = ResourceOverrides::new().set("ExpanderHeaderBackground", Color::rgb(1, 2, 3));
    plan(&mut graph, feedback().resource_overrides(overrides));
    let root = graph.root().unwrap();
    let changes = plan(&mut graph, feedback());
    assert!(
        matches!(
            &changes[..],
            [Mutation::SetProperties { object, set, clear }]
            if *object == root && set.is_empty() && clear.as_ref() == [PropertyId::Resources]
        ),
        "{changes:?}"
    );
    assert!(plan(&mut graph, feedback()).is_empty());
}

#[test]
fn navigation_uses_winui_items_in_both_selection_relations() {
    let mut graph = RetainedGraph::default();
    let item = |tag: &str, selected| {
        muxc::NavigationViewItem::new()
            .content(tag)
            .tag(tag)
            .is_selected(selected)
            .icon(Symbol::Home)
    };
    plan(
        &mut graph,
        muxc::NavigationView::new()
            .menu_items((item("home", true),))
            .footer_menu_items((item("settings", false),))
            .on_selected_tag_changed(|_| {})
            .on_display_mode_changed(|_| {})
            .on_is_pane_open_changed(|_| {})
            .is_pane_open(true)
            .pane_display_mode(NavigationViewPaneDisplayMode::Top)
            .content(ProgressRing::new()),
    );
    let object = graph.root().unwrap();
    let kind = graph.kind(object).unwrap();
    let footer = graph.children(object, RelationId::FooterMenuItems).unwrap()[0];
    assert_eq!(
        selection_contract(kind).unwrap().item,
        ObjectType::Muxc(Kind::NavigationViewItem)
    );
    assert!(
        selection_for_item_property(
            kind,
            RelationId::MenuItems,
            ObjectType::NavigationViewItem,
            PropertyId::IsSelected
        )
        .is_none()
    );
    let report = Observation::SetSelection {
        object,
        selected: ObservedSelection::Item(footer),
    };
    assert!(graph.apply_observation(report.clone(), false));
    assert!(!graph.apply_observation(report, false));
}

#[test]
fn tab_callbacks_use_live_keys_and_ignore_removed_tabs_and_duplicate_orders() {
    let mut graph = RetainedGraph::default();
    let close = Callback::new(|_: Key| {});
    let reorder = Callback::new(|_: Vec<Key>| {});
    let tabs = |names: &[&str]| {
        muxc::TabView::new()
            .selected_index(0usize)
            .on_close_requested(close.clone())
            .on_reordered(reorder.clone())
            .keyed_tab_items(names.iter().map(|&name| {
                keyed(
                    name,
                    muxc::TabViewItem::new()
                        .header(name)
                        .content(name)
                        .is_closable(true),
                )
            }))
    };
    let mutations = plan(&mut graph, tabs(&["first", "second"]));
    let object = graph.root().unwrap();
    let items = graph.children(object, RelationId::TabItems).unwrap();
    let (a, b) = (items[0], items[1]);
    let last_insert = mutations
        .iter()
        .rposition(|m| matches!(m, Mutation::Insert { .. }))
        .unwrap();
    let selection = mutations
        .iter()
        .position(|m| {
            matches!(m, Mutation::SetProperties { set,.. }
        if set.iter().any(|p|p.id==PropertyId::SelectedIndex))
        })
        .unwrap();
    assert!(selection > last_insert);
    let event = || {
        EventDispatch::new(
            object,
            EventId::TabCloseRequested,
            EventCall::Item(close.clone(), b),
        )
    };
    assert_eq!(
        graph.validate_event_dispatch(event()),
        Some(EventCall::Key(close.clone(), "second".into()))
    );
    let report = Observation::Reorder {
        object,
        relation: RelationId::TabItems,
        children: vec![b, a],
    };
    assert!(graph.apply_observation(report.clone(), false));
    assert!(!graph.apply_observation(report, false));
    let dispatch = EventDispatch::new(
        object,
        EventId::TabItemsChanged,
        EventCall::Items(reorder.clone(), vec![b, a]),
    );
    assert_eq!(
        graph.validate_event_dispatch(dispatch),
        Some(EventCall::Keys(
            reorder.clone(),
            vec!["second".into(), "first".into()]
        ))
    );
    plan(&mut graph, tabs(&["first"]));
    assert!(graph.validate_event_dispatch(event()).is_none());
}

#[test]
fn repeater_reuses_tokens_when_switching_to_a_lazy_reordered_source() {
    let mut graph = RetainedGraph::default();
    let views = muxc::ItemsRepeater::new().keyed_items([keyed("first", "1"), keyed("second", "2")]);
    plan(&mut graph, views);
    let count = Rc::new(Cell::new(0));
    let builds = Rc::clone(&count);
    let source = VirtualSource::new(
        1,
        3,
        |i| ["second", "third", "first"][i],
        move |i| {
            builds.set(builds.get() + 1);
            format!("row {i}")
        },
    );
    let mutations = plan(
        &mut graph,
        muxc::ItemsRepeater::new().virtual_source(source),
    );
    assert_eq!(count.get(), 0);
    assert!(
        mutations
            .iter()
            .any(|m| matches!(m, Mutation::SetVirtualSource {
                keys, source_revision: 1, .. } if keys.as_slice()==[1,2,0]
            ))
    );
    let items = graph
        .get(graph.root().unwrap())
        .unwrap()
        .virtual_items
        .as_ref()
        .unwrap();
    assert_eq!(items.items.view(1), Some(View::from("row 1")));
    assert_eq!(count.get(), 1);
}

#[test]
fn validates_typed_values_relations_and_keys_before_native_activation() {
    assert_panics("must be finite", || {
        muxc::NumberBox::new().value(f64::NAN);
    });
    assert_panics("at least -1", || {
        muxc::InfoBadge::new().value(-2);
    });
    assert_panics("must be positive", || {
        muxc::RadioButtons::new().max_columns(0);
    });
    assert_panics("not a valid child", || {
        plan(
            &mut RetainedGraph::default(),
            muxc::TabView::new().tab_items((Button::new(),)),
        );
    });
    assert_panics("duplicate key", || {
        plan(
            &mut RetainedGraph::default(),
            muxc::ItemsRepeater::new().keyed_items([keyed("same", "a"), keyed("same", "b")]),
        );
    });
}

#[test]
fn removing_a_subscription_retires_queued_occurrences() {
    let mut graph = RetainedGraph::default();
    let callback = Callback::new(|_: Option<usize>| {});
    plan(
        &mut graph,
        muxc::RadioButtons::new()
            .items_source(["A", "B"])
            .on_selection_changed(callback.clone())
            .selected_index(1usize),
    );
    let dispatch = EventDispatch::new(
        graph.root().unwrap(),
        EventId::SelectionChanged,
        EventCall::SelectionIndex(callback, Some(0)),
    );
    assert!(graph.validate_event_dispatch(dispatch.clone()).is_some());
    let mutations = plan(
        &mut graph,
        muxc::RadioButtons::new().items_source(["A", "B"]),
    );
    assert!(
        mutations
            .iter()
            .any(|m| matches!(m,Mutation::SetEvents{ clear,.. }
        if clear.as_ref()==[EventId::SelectionChanged]))
    );
    assert!(graph.validate_event_dispatch(dispatch).is_none());
}
