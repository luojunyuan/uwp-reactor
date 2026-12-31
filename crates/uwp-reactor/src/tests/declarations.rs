use super::*;

#[test]
fn button_padding_requires_finite_non_negative_values() {
    for value in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for padding in [
            Thickness::new(value, 0.0, 0.0, 0.0),
            Thickness::new(0.0, value, 0.0, 0.0),
            Thickness::new(0.0, 0.0, value, 0.0),
            Thickness::new(0.0, 0.0, 0.0, value),
        ] {
            assert!(std::panic::catch_unwind(|| Button::new().padding(padding)).is_err());
        }
    }
    Button::new().padding(0.0);
}

#[test]
fn text_box_padding_and_corners_require_finite_non_negative_values() {
    for value in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(std::panic::catch_unwind(|| TextBox::new().padding(value)).is_err());
        assert!(
            std::panic::catch_unwind(|| TextBox::new().corner_radius(CornerRadius::uniform(value)))
                .is_err()
        );
    }
    TextBox::new()
        .padding(0.0)
        .corner_radius(CornerRadius::uniform(0.0));
}

#[test]
fn scale_requires_non_negative_finite_native_factors() {
    for value in [
        -1.0,
        -f64::MIN_POSITIVE,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
    ] {
        assert!(std::panic::catch_unwind(|| Border::new().scale(value, 1.0)).is_err());
        assert!(std::panic::catch_unwind(|| Border::new().scale(1.0, value)).is_err());
    }
    Border::new().scale(0.0, 1.0);
    Border::new().scale(1.0, 0.0);
    Border::new().scale(0.25, 2.0);
    Border::new().scale(f64::from(f32::MAX), 1.0);
}

#[test]
fn font_icon_font_size_requires_finite_positive_values() {
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(std::panic::catch_unwind(|| FontIcon::new().font_size(value)).is_err());
    }
    FontIcon::new().font_size(16.0);
}

#[test]
fn text_block_line_height_requires_finite_non_negative_values() {
    for value in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(std::panic::catch_unwind(|| TextBlock::new().line_height(value)).is_err());
    }
    for value in [0.0, 0.5, 24.0] {
        TextBlock::new().line_height(value);
    }
}

#[test]
fn usize_keys_preserve_their_integer_value() {
    assert_eq!(Key::from(7usize), Key::from(7u64));
}

#[test]
fn callbacks_clone_without_clone_payloads() {
    struct Payload(u8);

    let callback = Callback::new(|payload: Payload| assert!(payload.0 < 2));
    let cloned = callback.clone();
    callback.call(Payload(0));
    cloned.call(Payload(1));

    let callback = RoutedCallback::new(|payload: Payload| payload.0 < 2);
    let cloned = callback.clone();
    assert!(callback.call(Payload(0)));
    assert!(cloned.call(Payload(1)));
}

#[test]
fn typed_relation_rejects_other_visual_kinds() {
    let contract = relation_contracts(ObjectType::Pivot)
        .iter()
        .find(|contract| contract.id == RelationId::Items)
        .unwrap();
    assert!(relation_accepts(contract, ObjectType::PivotItem));
    assert!(!relation_accepts(contract, ObjectType::Button));
}

#[test]
fn property_contract_enumeration_matches_point_lookup() {
    for kind in ALL_OBJECT_TYPES.iter().copied() {
        let contracts = property_contracts(kind);
        for id in ALL_PROPERTY_IDS.iter().copied() {
            assert_eq!(
                contracts.iter().find(|contract| contract.id == id).copied(),
                property_contract(kind, id),
                "{kind:?}.{id:?}"
            );
        }
        assert!(
            contracts
                .windows(2)
                .all(|pair| property_order(kind, pair[0].id) < property_order(kind, pair[1].id))
        );
    }
    let mut shared_shape = false;
    for (index, left) in ALL_OBJECT_TYPES.iter().copied().enumerate() {
        for right in ALL_OBJECT_TYPES.iter().copied().skip(index + 1) {
            let left = property_contracts(left);
            let right = property_contracts(right);
            if left == right {
                shared_shape = true;
                assert!(std::ptr::eq(left, right));
            }
        }
    }
    assert!(shared_shape);
}

#[test]
fn shared_value_builders_cover_the_public_family() {
    let resources = ResourceOverrides::new()
        .set("AccentFillColorDefaultBrush", Color::rgb(1, 2, 3))
        .set("ControlCornerRadius", CornerRadius::uniform(4.0))
        .set("ControlBorderThemeThickness", Thickness::uniform(1.0));
    let accelerators = KeyAccelerators::new([KeyAccelerator::new(
        AcceleratorKey::Enter,
        AcceleratorModifiers::Control,
        || {},
    )]);

    let _ = Grid::new()
        .background(ThemeBrush::SolidBackground)
        .key_accelerators(accelerators.clone())
        .keyed_children([
            keyed(
                "button",
                Button::new()
                    .background(Color::rgb(4, 5, 6))
                    .resource_overrides(resources)
                    .style(ButtonStyle::Accent)
                    .key_accelerators(accelerators),
            ),
            keyed(
                "link",
                HyperlinkButton::new()
                    .navigate_uri("https://example.com")
                    .unwrap(),
            ),
            keyed(
                "border",
                Border::new()
                    .background(ThemeBrush::CardBackground)
                    .border_brush(ThemeBrush::CardStroke)
                    .opacity_transition(Duration::from_millis(100))
                    .scale(0.95, 0.95)
                    .scale_transition(Duration::from_millis(120)),
            ),
            keyed(
                "text",
                TextBlock::new()
                    .text("Text")
                    .foreground(ThemeBrush::PrimaryText),
            ),
            keyed(
                "input",
                TextBox::new()
                    .text("Text")
                    .background(Color::rgb(7, 8, 9))
                    .border_brush(ThemeBrush::Accent)
                    .border_thickness(Thickness::uniform(2.0)),
            ),
            keyed(
                "rectangle",
                Rectangle::new()
                    .fill(ThemeBrush::Accent)
                    .stroke(Color::rgb(10, 11, 12)),
            ),
            keyed(
                "ellipse",
                Ellipse::new()
                    .fill(Color::rgb(13, 14, 15))
                    .stroke(ThemeBrush::SystemCritical),
            ),
            keyed("line", Line::new().stroke(ThemeBrush::AccentText)),
            keyed(
                "bitmap",
                BitmapIcon::new()
                    .uri_source("ms-appx:///Assets/icon.png")
                    .unwrap(),
            ),
            keyed("path", PathIcon::new().data("M 0,0 L 8,8")),
        ]);
}

#[test]
fn shared_value_validation_rejects_invalid_inputs() {
    for (x, y) in [
        (f64::NAN, 0.0),
        (0.0, f64::INFINITY),
        (f64::MAX, 0.0),
        (0.0, -f64::MAX),
    ] {
        assert!(std::panic::catch_unwind(|| Border::new().translation(x, y)).is_err());
        assert!(
            std::panic::catch_unwind(|| validate_property(
                ObjectType::Border,
                &Property {
                    id: PropertyId::Translation,
                    value: PropertyValue::Vector2([x, y]),
                }
            ))
            .is_err()
        );
    }
    assert!(HyperlinkButton::new().navigate_uri("not a uri").is_err());
    assert!(BitmapIcon::new().uri_source("").is_err());
    assert!(
        std::panic::catch_unwind(|| {
            ResourceOverrides::new().set("", Color::rgb(0, 0, 0));
        })
        .is_err()
    );
    assert!(
        std::panic::catch_unwind(|| {
            ResourceOverrides::new().set("Bad", Thickness::uniform(f64::NAN));
        })
        .is_err()
    );
}

#[test]
fn grid_placement_builders_enforce_native_boundaries() {
    assert!(std::panic::catch_unwind(|| Button::new().grid_row(-1)).is_err());
    assert!(std::panic::catch_unwind(|| Button::new().grid_column(-1)).is_err());
    assert!(std::panic::catch_unwind(|| Button::new().grid_row_span(-1)).is_err());
    assert!(std::panic::catch_unwind(|| Button::new().grid_row_span(0)).is_err());
    assert!(std::panic::catch_unwind(|| Button::new().grid_column_span(-1)).is_err());
    assert!(std::panic::catch_unwind(|| Button::new().grid_column_span(0)).is_err());

    Button::new()
        .grid_row(0)
        .grid_row(1)
        .grid_column(0)
        .grid_column(1)
        .grid_row_span(1)
        .grid_column_span(1);
}

#[test]
fn grid_length_builders_enforce_native_boundaries() {
    for value in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(std::panic::catch_unwind(|| GridLength::Pixel(value)).is_err());
        assert!(std::panic::catch_unwind(|| GridLength::Star(value)).is_err());
        assert!(std::panic::catch_unwind(|| GridLength::Auto.min(value)).is_err());
        assert!(std::panic::catch_unwind(|| GridLength::Auto.max(value)).is_err());
    }
    assert!(std::panic::catch_unwind(|| GridLength::Auto.max(1.0).min(2.0)).is_err());
    assert!(std::panic::catch_unwind(|| GridLength::Auto.min(2.0).max(1.0)).is_err());

    Grid::new().rows([
        GridLength::Auto,
        GridLength::STAR,
        GridLength::Pixel(0.0).min(0.0).max(1.0),
        GridLength::Star(2.0),
    ]);
}

#[test]
fn uwp_schema_accounts_for_every_reference_object() {
    let schema = include_str!("../../metadata/schema.toml");
    let mut expected = schema
        .split("[[objects]]")
        .skip(1)
        .map(|section| {
            section
                .lines()
                .find_map(|line| line.trim().strip_prefix("name = \""))
                .unwrap()
                .trim_end_matches('"')
        })
        .collect::<BTreeSet<_>>();
    for missing in [
        "TitleBar",
        "BreadcrumbBar",
        "NumberBox",
        "RadioButtons",
        "ItemsRepeater",
        "InfoBadge",
        "InfoBar",
        "ScrollView",
        "ImageIcon",
        "Expander",
        "SelectorBar",
        "SelectorBarItem",
        "TabView",
        "TabViewItem",
        "TeachingTip",
        "WebView2",
        "SystemBackdropElement",
    ] {
        assert!(
            expected.remove(missing),
            "{missing} is no longer in the reference schema"
        );
    }
    let actual = ALL_OBJECT_TYPES
        .iter()
        .map(|kind| format!("{kind:?}"))
        .collect::<BTreeSet<_>>();
    assert_eq!(actual, expected.into_iter().map(str::to_owned).collect());
}

#[test]
fn menu_reuses_callbacks_but_rebuilds_for_a_new_icon_or_placement() {
    let menu = |symbol| {
        Menu::new(
            [MenuItem::item_with_icon("go", "Go", Icon::symbol(symbol))],
            |_| {},
        )
    };
    let original = menu(Symbol::Home);
    assert!(original.same_content(&menu(Symbol::Home)));
    assert!(!original.same_content(&menu(Symbol::Edit)));
    assert!(!original.same_content(&menu(Symbol::Home).placement(FlyoutPlacement::Bottom)));
}

#[test]
fn combobox_item_tooltips_can_be_combined_with_a_controlled_selection() {
    let combo: View = ComboBox::new()
        .item_tooltips(true)
        .items_source(["One", "Two"])
        .selected_index(1)
        .into();
    let DeclaredNode::Object(combo) = combo.0 else {
        unreachable!()
    };
    DeclarationValidator::default().validate(&combo);
    assert!(
        property_order(ObjectType::ComboBox, PropertyId::ItemTooltips)
            < property_order(ObjectType::ComboBox, PropertyId::ItemsSource)
    );
}

#[test]
#[should_panic(expected = "duplicate key")]
fn context_menu_rejects_duplicate_nested_keys() {
    let menu = [
        MenuItem::item("duplicate", "First"),
        MenuItem::submenu(
            "submenu",
            "Submenu",
            [MenuItem::item("duplicate", "Second")],
        ),
    ];
    validate_menu_items(&menu, &mut HashSet::new());
}

#[test]
fn list_view_accepts_either_explicit_or_virtual_items() {
    fn validate(view: View) -> usize {
        let DeclaredNode::Object(root) = view.0 else {
            unreachable!()
        };
        DeclarationValidator::default().validate(&root)
    }
    let source = VirtualSource::new(
        0,
        10_000,
        |i| i as u64,
        |_| -> View { panic!("validation must not realize rows") },
    );
    assert_eq!(
        validate(
            ListView::new()
                .items([DataItem::new("first", "First")])
                .into()
        ),
        2
    );
    assert_eq!(
        validate(ListView::new().virtual_source(source.clone()).into()),
        1
    );
    assert_panics("a virtual list cannot also have explicit items", || {
        validate(
            ListView::new()
                .virtual_source(source)
                .items([DataItem::new("first", "First")])
                .into(),
        );
    });
}
