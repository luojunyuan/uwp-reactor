use super::*;
use bindings::Application;
use bindings::*;

use windows_core::Result;

implement_decl! {
    #[compose]
    impl ReactorApplicationOverrides as pub ReactorApplicationOverrides_Impl:
        [IApplicationOverrides]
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
impl IApplicationOverrides_Impl for ReactorApplicationOverrides_Impl {
    fn OnActivated(&self, _: Ref<IActivatedEventArgs>) -> Result<()> {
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
    fn OnLaunched(&self, _args: Ref<LaunchActivatedEventArgs>) -> Result<()> {
        let launch = self.on_launched.lock().unwrap().take();
        match launch {
            Some(launch) => launch(),
            None => Window::Current()?.Activate(),
        }
    }
}

pub(super) fn create_application(on_launched: LaunchHandler) -> Result<Application> {
    Application::compose(ReactorApplicationOverrides::new(on_launched))
}
