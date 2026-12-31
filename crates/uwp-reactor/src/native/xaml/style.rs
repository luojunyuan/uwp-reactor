use super::*;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct NativeStyleState {
    base: Option<ButtonStyle>,
    brushes: BTreeMap<PropertyId, ThemeBrush>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct NativeStyleKey {
    kind: ObjectType,
    base: Option<ButtonStyle>,
    brushes: Vec<(PropertyId, ThemeBrush)>,
}

impl WinUiAdapter {
    pub(super) fn set_resource_overrides(
        &mut self,
        object: ObjectId,
        resources: &ResourceOverrides,
    ) -> Result<(), WinUiError> {
        let element = self.ui_element(object)?;
        let dictionary = element.cast::<native::IFrameworkElement>()?.Resources()?;
        let map = dictionary.cast::<IMap<IInspectable, IInspectable>>()?;
        let desired = resources
            .values()
            .map(|(key, _)| key.to_string())
            .collect::<HashSet<_>>();
        if let Some(previous) = self.resource_override_keys.get(&object) {
            for key in previous.difference(&desired) {
                let key = windows_reference::IReference::from(key.as_str());
                if map.HasKey(&key)? {
                    map.Remove(&key)?;
                }
            }
        }
        for (key, value) in resources.values() {
            let key = windows_reference::IReference::from(key);
            let value: IInspectable = match value {
                ResourceValue::Color(value) => solid_color_brush(*value)?.into(),
                ResourceValue::Thickness(value) => {
                    windows_reference::IReference::from(native::Thickness {
                        left: value.left,
                        top: value.top,
                        right: value.right,
                        bottom: value.bottom,
                    })
                    .into()
                }
                ResourceValue::CornerRadius(value) => {
                    windows_reference::IReference::from(native::CornerRadius {
                        top_left: value.top_left,
                        top_right: value.top_right,
                        bottom_right: value.bottom_right,
                        bottom_left: value.bottom_left,
                    })
                    .into()
                }
            };
            map.Insert(&key, &value)?;
        }
        if desired.is_empty() {
            self.resource_override_keys.remove(&object);
        } else {
            self.resource_override_keys.insert(object, desired);
        }
        #[cfg(feature = "winui2")]
        if matches!(self.kind(object)?, ObjectType::Muxc(_))
            && element.cast::<native::IFrameworkElement7>()?.IsLoaded()?
        {
            // A live template caches ThemeResource lookups even after the local
            // dictionary changes. Re-evaluate this subtree, preserving its theme.
            let theme = element.cast::<native::IFrameworkElement2>()?;
            let requested = theme.RequestedTheme()?;
            let actual = element
                .cast::<native::IFrameworkElement6>()?
                .ActualTheme()?;
            theme.SetRequestedTheme(if actual == native::ElementTheme::Dark {
                native::ElementTheme::Light
            } else {
                native::ElementTheme::Dark
            })?;
            theme.SetRequestedTheme(requested)?;
        }
        Ok(())
    }

    pub(super) fn set_button_style(
        &mut self,
        object: ObjectId,
        value: Option<ButtonStyle>,
    ) -> Result<(), WinUiError> {
        let base = match value {
            None | Some(ButtonStyle::Default) => None,
            Some(value) => Some(value),
        };
        // State exists only while a style is applied, so clearing without state is a no-op.
        if base.is_none() && !self.style_states.contains_key(&object) {
            return Ok(());
        }
        self.style_states.entry(object).or_default().base = base;
        self.apply_style_state(object)
    }

    pub(super) fn set_theme_brush(
        &mut self,
        object: ObjectId,
        property: PropertyId,
        value: Option<ThemeBrush>,
    ) -> Result<(), WinUiError> {
        if value.is_none() && !self.style_states.contains_key(&object) {
            return Ok(());
        }
        let state = self.style_states.entry(object).or_default();
        if let Some(value) = value {
            state.brushes.insert(property, value);
        } else {
            state.brushes.remove(&property);
        }
        self.apply_style_state(object)
    }

    fn apply_style_state(&mut self, object: ObjectId) -> Result<(), WinUiError> {
        let kind = self.kind(object)?;
        let state = self.style_states.get(&object).cloned().unwrap_or_default();
        let element = self
            .ui_element(object)?
            .cast::<native::IFrameworkElement>()?;
        if state.base.is_none() && state.brushes.is_empty() {
            self.style_states.remove(&object);
            element.SetStyle(None::<&native::Style>)?;
            return Ok(());
        }
        let key = NativeStyleKey {
            kind,
            base: state.base,
            brushes: state
                .brushes
                .iter()
                .map(|(property, brush)| (*property, *brush))
                .collect(),
        };
        let style = if let Some(style) = self.style_cache.get(&key) {
            style.clone()
        } else {
            let (target, properties) =
                theme_style_info(kind).ok_or(WinUiError::InvalidObject(object))?;
            let base_resource = button_style_resource(state.base)?;
            let based_on = base_resource
                .map(|resource| format!(" BasedOn='{{StaticResource {resource}}}'"))
                .unwrap_or_default();
            let mut xaml = format!(
                "<Style xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' \
                 TargetType='{target}'{based_on}>"
            );
            // The system dictionary and some WinUI versions have no subtle style.
            if state.base == Some(ButtonStyle::Subtle) && base_resource.is_none() {
                for (property, name) in [
                    (PropertyId::Background, "Background"),
                    (PropertyId::BorderBrush, "BorderBrush"),
                ] {
                    if !state.brushes.contains_key(&property) {
                        xaml.push_str(&format!("<Setter Property='{name}' Value='Transparent'/>"));
                    }
                }
            }
            for (property, native_name) in properties {
                if let Some(brush) = state.brushes.get(property) {
                    xaml.push_str(&format!(
                        "<Setter Property='{native_name}' Value='{{ThemeResource {}}}'/>",
                        theme_resource_key(*brush)?
                    ));
                }
            }
            xaml.push_str("</Style>");
            let style = native::XamlReader::Load(&xaml)?.cast::<native::Style>()?;
            self.style_cache.insert(key, style.clone());
            style
        };
        element.SetStyle(&style)?;
        Ok(())
    }
}

fn button_style_resource(style: Option<ButtonStyle>) -> Result<Option<&'static str>, WinUiError> {
    Ok(match style {
        Some(ButtonStyle::Accent) => Some("AccentButtonStyle"),
        Some(ButtonStyle::TextLink) => Some("TextBlockButtonStyle"),
        #[cfg(feature = "winui2")]
        Some(ButtonStyle::Subtle) if has_resource("SubtleButtonStyle")? => {
            Some("SubtleButtonStyle")
        }
        _ => None,
    })
}

fn theme_resource_key(brush: ThemeBrush) -> Result<&'static str, WinUiError> {
    #[cfg(feature = "winui2")]
    {
        let key = match brush {
            ThemeBrush::Accent => "AccentFillColorDefaultBrush",
            ThemeBrush::AccentText => "AccentTextFillColorPrimaryBrush",
            ThemeBrush::PrimaryText => "TextFillColorPrimaryBrush",
            ThemeBrush::SecondaryText => "TextFillColorSecondaryBrush",
            ThemeBrush::SolidBackground => "SolidBackgroundFillColorBaseBrush",
            ThemeBrush::CardBackground => "CardBackgroundFillColorDefaultBrush",
            ThemeBrush::CardStroke => "CardStrokeColorDefaultBrush",
            ThemeBrush::SystemCritical => "SystemFillColorCriticalBrush",
            ThemeBrush::SystemCriticalBackground => "SystemFillColorCriticalBackgroundBrush",
        };
        if has_resource(key)? {
            return Ok(key);
        }
    }
    Ok(brush.resource_key())
}

// Check availability once when creating the style. Keep the ThemeResource
// expression so the brush is re-evaluated after a light/dark theme change.
#[cfg(feature = "winui2")]
fn has_resource(name: &str) -> Result<bool, WinUiError> {
    if crate::native::muxc::current_resources() == crate::muxc::ControlsResourcesVersion::System {
        return Ok(false);
    }
    let resources = native::Application::Current()?.Resources()?;
    Ok(resources
        .cast::<IMap<IInspectable, IInspectable>>()?
        .HasKey(&windows_reference::IReference::from(name))?)
}
