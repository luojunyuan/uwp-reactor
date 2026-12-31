use super::*;
use app_shim::create_application;
use windows_collections::*;
use windows_core::{ComObject, Event as WinEvent, IUnknownImpl};
use windows_core::{HRESULT, HSTRING, IInspectable, Interface, Ref, implement_decl};

#[allow(
    clippy::upper_case_acronyms,
    clippy::type_complexity,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals
)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/windows_ui_xaml.rs"));

    impl CoreDispatcher {
        pub(crate) fn current() -> windows_core::Result<Self> {
            CoreWindow::GetForCurrentThread()?.Dispatcher()
        }

        pub(crate) fn enqueue(
            &self,
            priority: CoreDispatcherPriority,
            handler: &DispatchedHandler,
        ) -> windows_core::Result<bool> {
            match self.RunAsync(priority, handler) {
                Ok(_) => Ok(true),
                Err(e) if e.code().0 == 0x80000013u32 as i32 => Ok(false),
                Err(e) => Err(e),
            }
        }
    }
}

mod app;
mod app_shim;
mod local;
mod xaml;

pub use app::*;
pub use xaml::*;
