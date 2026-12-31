use super::bindings::{self as xaml, Microsoft::UI::Xaml as mux};
use crate::muxc::ControlsResourcesVersion;
use std::cell::{Cell, OnceCell};
use windows_core::{Interface, Result};

mod resources;

type Provider = mux::XamlTypeInfo::XamlControlsXamlMetaDataProvider;
type Dictionary = mux::Controls::XamlControlsResources;

thread_local! {
    static PROVIDER: OnceCell<Provider> = const { OnceCell::new() };
    static VERSION: Cell<ControlsResourcesVersion> = const { Cell::new(ControlsResourcesVersion::System) };
    static TEMPLATES_LOADED: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn metadata_provider() -> Result<Provider> {
    PROVIDER.with(|slot| {
        if let Some(provider) = slot.get() {
            return Ok(provider.clone());
        }
        let provider = Provider::new()?;
        let _ = slot.set(provider.clone());
        Ok(provider)
    })
}

pub(super) fn current_resources() -> ControlsResourcesVersion {
    VERSION.get()
}

fn dictionary(version: ControlsResourcesVersion) -> Result<xaml::ResourceDictionary> {
    use mux::Controls::ControlsResourcesVersion as Native;
    let requested = match version {
        ControlsResourcesVersion::Version1 => Native::Version1,
        ControlsResourcesVersion::Version2 | ControlsResourcesVersion::System => Native::Version2,
    };
    let dictionary = Dictionary::new()?;
    let resources = dictionary.cast::<mux::Controls::IXamlControlsResources3>()?;
    resources.SetControlsResourcesVersion(requested)?;
    if resources.ControlsResourcesVersion()? != requested {
        return Err(xaml::E_FAIL.into());
    }
    dictionary.cast()
}

// Called by the one-shot launch handler and each new view's dispatcher. WinUI
// records the chosen version in thread-local storage when the dictionary loads.
pub(super) fn initialize_view(version: ControlsResourcesVersion) -> Result<()> {
    if version != ControlsResourcesVersion::System {
        let resources = dictionary(version)?;
        let merged = xaml::Application::Current()?
            .Resources()?
            .MergedDictionaries()?;
        // Some views see the existing application dictionary. Never merge twice.
        for index in 0..merged.Size()? {
            if let Ok(existing) = merged
                .GetAt(index)?
                .cast::<mux::Controls::IXamlControlsResources3>()
            {
                let expected = resources.cast::<mux::Controls::IXamlControlsResources3>()?;
                if existing.ControlsResourcesVersion()? != expected.ControlsResourcesVersion()? {
                    return Err(xaml::E_FAIL.into());
                }
                VERSION.set(version);
                return Ok(());
            }
        }
        // Later merged dictionaries and the application's own entries win.
        merged.InsertAt(0, &resources)?;
    }
    VERSION.set(version);
    Ok(())
}

// WinUI initializes attached properties when XamlControlsResources is constructed.
// A ResourceDictionary can have only one parent. Give each WinUI control its
// own local dictionary, leaving unrelated system subtrees alone.
pub(super) fn local_resources() -> Result<Option<xaml::ResourceDictionary>> {
    if current_resources() == ControlsResourcesVersion::System {
        if !TEMPLATES_LOADED.get() {
            resources::install_template_resources()?;
            TEMPLATES_LOADED.set(true);
        }
        return dictionary(ControlsResourcesVersion::System).map(Some);
    }
    Ok(None)
}
