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

    // Preserve the system adapter's flat imports when the shared projection
    // also contains identically named Microsoft.UI.Xaml controls.
    #[cfg(feature = "winui2")]
    pub(super) use Windows::{
        ApplicationModel::{Activation::*, Core::*, DataTransfer::*},
        Foundation::{Numerics::*, *},
        Storage::Streams::*,
        System::*,
        UI::{
            Composition::*,
            Core::*,
            Text::*,
            ViewManagement::*,
            Xaml::{
                Automation::{Peers::*, Provider::*, *},
                Controls::{Primitives::*, *},
                Documents::*,
                Hosting::*,
                Input::*,
                Interop::*,
                Markup::*,
                Media::{Animation::*, Imaging::*, *},
                Shapes::*,
                *,
            },
            *,
        },
        Win32::*,
    };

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
#[cfg(feature = "winui2")]
mod muxc;
mod xaml;

pub use app::*;
pub use xaml::*;
