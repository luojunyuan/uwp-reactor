use std::cell::Cell;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use crate::component::Component;
use crate::native::{ApplicationRuntime, Runtime};
use crate::xaml::{
    Application, ApplicationInitializationCallback, CachedFileUpdaterActivatedEventArgs,
    FileActivatedEventArgs, FileOpenPickerActivatedEventArgs, FileSavePickerActivatedEventArgs,
    IActivatedEventArgs, IApplicationFactory, IApplicationOverrides, IApplicationOverrides_Impl,
    LaunchActivatedEventArgs, SearchActivatedEventArgs, ShareTargetActivatedEventArgs,
    WindowCreatedEventArgs,
};
use crate::{Error, Result};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows_core::{Compose, Interface, Ref, implement};

struct MtaApartment(PhantomData<std::rc::Rc<()>>);

impl MtaApartment {
    fn init() -> Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        }
        Ok(Self(PhantomData))
    }
}

impl Drop for MtaApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

thread_local! {
    static APPLICATION_RUNNING: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn start<C: Component>(input: C::Input) -> Result<()> {
    let _apartment = MtaApartment::init()?;
    if APPLICATION_RUNNING.with(|running| running.replace(true)) {
        return Err(Error::new(
            windows_core::HRESULT(0x80004005u32 as i32),
            "an application is already running on this thread",
        ));
    }

    let input = Arc::new(Mutex::new(Some(input)));
    let startup_error = Arc::new(Mutex::new(None));
    let callback_input = Arc::clone(&input);
    let callback_error = Arc::clone(&startup_error);
    let callback = ApplicationInitializationCallback::new(move |_| {
        let input = callback_input
            .lock()
            .expect("application input mutex poisoned")
            .take();
        let result = input
            .ok_or_else(crate::native::startup_error)
            .and_then(|input| compose_application(UwpApplication::<C>::new(input)).map(|_| ()));
        match result {
            Ok(()) => {}
            Err(error) => {
                callback_error
                    .lock()
                    .expect("startup error mutex poisoned")
                    .replace(error);
            }
        }
    });
    let start_result = Application::Start(&callback);
    APPLICATION_RUNNING.with(|running| running.set(false));
    if let Some(error) = startup_error
        .lock()
        .expect("startup error mutex poisoned")
        .take()
    {
        return Err(error);
    }
    start_result
}

#[implement(IApplicationOverrides, Compose = true)]
struct UwpApplication<C: Component> {
    input: Mutex<Option<C::Input>>,
    runtime: Mutex<Option<Arc<Mutex<Runtime<C>>>>>,
    marker: PhantomData<fn() -> C>,
}

impl<C: Component> UwpApplication<C> {
    fn new(input: C::Input) -> Self {
        Self {
            input: Mutex::new(Some(input)),
            runtime: Mutex::new(None),
            marker: PhantomData,
        }
    }
}

#[allow(non_snake_case)]
impl<C: Component> IApplicationOverrides_Impl for UwpApplication_Impl<C> {
    fn OnActivated(&self, _: Ref<IActivatedEventArgs>) -> Result<()> {
        Ok(())
    }

    fn OnLaunched(&self, _: Ref<LaunchActivatedEventArgs>) -> Result<()> {
        let existing_window = self
            .runtime
            .lock()
            .expect("runtime mutex poisoned")
            .as_ref()
            .map(|runtime| {
                runtime
                    .lock()
                    .expect("runtime mutex poisoned")
                    .window
                    .clone()
            });
        if let Some(window) = existing_window {
            return window.activate();
        }

        let input = self
            .input
            .lock()
            .expect("application input mutex poisoned")
            .take()
            .ok_or_else(crate::native::startup_error)?;
        let runtime = ApplicationRuntime::launch::<C>(input)?;
        self.runtime
            .lock()
            .expect("runtime mutex poisoned")
            .replace(runtime);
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
}

fn compose_application<T>(compose: T) -> Result<Application>
where
    T: Compose,
{
    static SHARED: windows_core::imp::FactoryCache<Application, IApplicationFactory> =
        windows_core::imp::FactoryCache::new();

    SHARED.call(|this| unsafe {
        let (derived, base) = Compose::compose(compose);
        let mut result = core::mem::zeroed();
        (Interface::vtable(this).CreateInstance)(
            Interface::as_raw(this),
            core::mem::transmute_copy(&derived),
            base as *mut _ as _,
            &mut result,
        )
        .ok()?;
        let _ = &derived;
        windows_core::imp::from_abi(result)
    })
}
