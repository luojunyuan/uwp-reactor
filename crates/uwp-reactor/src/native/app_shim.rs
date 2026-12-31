use super::*;
use bindings::Application;
use bindings::*;

use windows_core::Result;

#[cfg(not(feature = "winui2"))]
implement_decl! {
    #[compose]
    impl ReactorApplicationOverrides as pub ReactorApplicationOverrides_Impl:
        [IApplicationOverrides]
}

#[cfg(feature = "winui2")]
implement_decl! {
    #[compose]
    impl ReactorApplicationOverrides as pub ReactorApplicationOverrides_Impl:
        [IApplicationOverrides, IXamlMetadataProvider]
}

#[cfg(feature = "winui2")]
impl IXamlMetadataProvider_Impl for ReactorApplicationOverrides_Impl {
    fn GetXamlType(&self, name: &TypeName) -> Result<IXamlType> {
        muxc::metadata_provider()?.GetXamlType(name)
    }

    fn GetXamlTypeByFullName(&self, name: &HSTRING) -> Result<IXamlType> {
        muxc::metadata_provider()?.GetXamlTypeByFullName(&name.to_string_lossy())
    }

    fn GetXmlnsDefinitions(&self) -> Result<windows_core::Array<XmlnsDefinition>> {
        muxc::metadata_provider()?.GetXmlnsDefinitions()
    }
}

type LaunchHandler = Box<dyn FnOnce() -> Result<()> + Send>;

pub struct ReactorApplicationOverrides {
    on_launched: Mutex<Option<LaunchHandler>>,
}

impl ReactorApplicationOverrides {
    fn new(on_launched: LaunchHandler) -> Self {
        Self {
            on_launched: Mutex::new(Some(on_launched)),
        }
    }
}
impl ReactorApplicationOverrides_Impl {
    fn launch_or_activate(&self) -> Result<()> {
        let launch = self.on_launched.lock().unwrap().take();
        match launch {
            Some(launch) => launch(),
            None => Window::Current()?.Activate(),
        }
    }
}

impl IApplicationOverrides_Impl for ReactorApplicationOverrides_Impl {
    fn OnActivated(&self, args: Ref<IActivatedEventArgs>) -> Result<()> {
        if args.ok()?.Kind()? == ActivationKind::Protocol {
            return self.launch_or_activate();
        }
        Ok(())
    }

    fn OnFileActivated(&self, _: Ref<FileActivatedEventArgs>) -> Result<()> {
        Ok(())
    }

    fn OnSearchActivated(&self, _: Ref<SearchActivatedEventArgs>) -> Result<()> {
        Ok(())
    }

    fn OnShareTargetActivated(&self, _: Ref<ShareTargetActivatedEventArgs>) -> Result<()> {
        Ok(())
    }

    fn OnFileOpenPickerActivated(&self, _: Ref<FileOpenPickerActivatedEventArgs>) -> Result<()> {
        Ok(())
    }

    fn OnFileSavePickerActivated(&self, _: Ref<FileSavePickerActivatedEventArgs>) -> Result<()> {
        Ok(())
    }

    fn OnCachedFileUpdaterActivated(
        &self,
        _: Ref<CachedFileUpdaterActivatedEventArgs>,
    ) -> Result<()> {
        Ok(())
    }

    fn OnWindowCreated(&self, _: Ref<WindowCreatedEventArgs>) -> Result<()> {
        Ok(())
    }
    fn OnLaunched(&self, args: Ref<LaunchActivatedEventArgs>) -> Result<()> {
        if args
            .ok()?
            .cast::<IPrelaunchActivatedEventArgs>()?
            .PrelaunchActivated()?
        {
            return Ok(());
        }
        self.launch_or_activate()
    }
}

pub(super) fn create_application(on_launched: LaunchHandler) -> Result<Application> {
    Application::compose(ReactorApplicationOverrides::new(on_launched))
}
