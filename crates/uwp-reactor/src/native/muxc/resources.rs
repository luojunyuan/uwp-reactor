//! System mode keeps WinUI's implicit control styles local. WinUI 2.8.7
//! nevertheless resolves named resources in Generic.xaml at application scope,
//! even for controls not on screen (for example TabViewScrollButtonBackground).

use super::{ControlsResourcesVersion, dictionary, xaml};
use windows_collections::IMap;
use windows_core::{HSTRING, IInspectable, Interface, Result};
use windows_reference::IReference;

type Map = IMap<IInspectable, IInspectable>;

pub(super) fn install_template_resources() -> Result<()> {
    let source = dictionary(ControlsResourcesVersion::System)?;
    let fallback = xaml::ResourceDictionary::new()?;
    let themes = source.ThemeDictionaries()?;
    let target = fallback.ThemeDictionaries()?;
    for name in ["Default", "Light", "HighContrast"] {
        let key = IReference::from(name);
        if themes.HasKey(&key)? {
            let theme = xaml::ResourceDictionary::new()?;
            copy_resources(&themes.Lookup(&key)?.cast()?, &theme.cast()?, true)?;
            target.Insert(&key, &theme)?;
        }
    }
    copy_resources(&source.cast()?, &fallback.cast()?, false)?;
    // Existing application entries and later merged dictionaries take precedence.
    xaml::Application::Current()?
        .Resources()?
        .MergedDictionaries()?
        .InsertAt(0, &fallback)
}

fn copy_resources(source: &Map, target: &Map, theme: bool) -> Result<()> {
    // An implicit Style is keyed by TypeName. Accept only named dependencies
    // of the WinUI templates. A named BasedOn target such as DefaultButtonStyle
    // must be available without replacing the implicit system Button style.
    let mut keys = Vec::new();
    let iter = source.First()?;
    while iter.HasCurrent()? {
        let key = iter.Current()?.Key()?;
        if let Ok(name) = key.cast::<IReference<HSTRING>>() {
            let name = name.Value()?.to_string_lossy();
            if template_resource(&name, theme) {
                keys.push((key, name.ends_with("Converter")));
            }
        }
        iter.MoveNext()?;
    }
    for (key, converter) in keys {
        let value = source.Lookup(&key)?;
        // XAML converters are single-parent dependency objects. Detach them
        // from the temporary dictionary after the iterator has finished.
        if converter {
            source.Remove(&key)?;
        }
        target.Insert(&key, &value)?;
    }
    Ok(())
}

fn template_resource(name: &str, theme: bool) -> bool {
    const CONTROLS: &[&str] = &[
        "BreadcrumbBar",
        "Expander",
        "InfoBadge",
        "InfoBar",
        "MUX_NavigationView",
        "NumberBox",
        "PipsPager",
        "ProgressRing",
        "RadioButtons",
        "TabView",
        "TeachingTip",
    ];
    if CONTROLS.iter().any(|prefix| name.starts_with(prefix)) {
        return true;
    }
    // NavigationView has a system counterpart. Exclude the named pane styles,
    // dimensions and item brushes already supplied by the system dictionary.
    if name.starts_with("NavigationView") || name.starts_with("TopNavigationView") {
        return if theme {
            name.starts_with("NavigationViewButton")
                || matches!(
                    name,
                    "NavigationViewContentGridBorderBrush"
                        | "NavigationViewContentBackground"
                        | "NavigationViewItemHeaderForeground"
                        | "NavigationViewItemSeparatorForeground"
                        | "TopNavigationViewItemSeparatorForeground"
                )
        } else {
            !matches!(
                name,
                "NavigationViewToggleBorderThickness"
                    | "NavigationViewItemBorderThickness"
                    | "NavigationViewTopPaneHeight"
                    | "NavigationViewTitleHeaderContentControlTextStyle"
                    | "NavigationViewPaneSearchButtonStyle"
                    | "NavigationViewOverflowButtonStyleWhenPaneOnTop"
                    | "NavigationViewOverflowButtonNoLabelStyleWhenPaneOnTop"
                    | "NavigationViewItemInnerHeaderMargin"
                    | "NavigationViewItemHeaderTextStyle"
                    | "NavigationViewCompactPaneLength"
                    | "NavigationViewAutoSuggestBoxMargin"
            )
        };
    }
    name.ends_with("CornerRadiusFilterConverter")
        || name.ends_with("CornerRadiusDoubleValueConverter")
        || name.ends_with("ThicknessFilterConverter")
        || matches!(
            name,
            "AlternateCloseButtonStyle"
                | "ControlCornerRadius"
                | "OverlayCornerRadius"
                | "DefaultButtonStyle"
                | "DefaultHyperlinkButtonStyle"
                | "DefaultInfoBadgeStyle"
                | "DefaultListViewItemStyle"
                | "DefaultRadioButtonStyle"
                | "DefaultRepeatButtonStyle"
                | "DefaultTextBoxStyle"
                | "TextBoxIconFontSize"
                | "TextBoxInnerButtonMargin"
                | "TextControlBorderThemeThicknessFocused"
        )
}

#[test]
fn system_templates_keep_stock_styles_and_system_navigation_brush_keys() {
    for key in [
        "AccentButtonStyle",
        "TextBlockButtonStyle",
        "ButtonBackground",
        "TextFillColorPrimaryBrush",
        "NavigationViewItemForeground",
        "NavigationViewDefaultPaneBackground",
    ] {
        assert!(!template_resource(key, true), "{key}");
    }
    assert!(!template_resource("NavigationViewCompactPaneLength", false));
    assert!(template_resource("TabViewScrollButtonBackground", true));
    assert!(template_resource("DefaultRepeatButtonStyle", false));
    assert!(template_resource("RightCornerRadiusFilterConverter", false));
    assert!(template_resource(
        "NavigationViewButtonHolderGridMargin",
        false
    ));
}
