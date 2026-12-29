use std::sync::{Arc, Mutex};

use crate::Result;
use crate::xaml::{CoreDispatcherPriority, DispatchedHandler, UIElement, Window};

#[derive(Clone, Debug)]
pub struct WindowHandle(pub(crate) Window);

impl WindowHandle {
    pub fn current() -> Result<Self> {
        Ok(Self(Window::Current()?))
    }

    pub fn close(&self) -> Result<()> {
        self.0.Close()
    }

    pub(crate) fn set_content(&self, content: &UIElement) -> Result<()> {
        self.0.SetContent(content)
    }

    pub(crate) fn activate(&self) -> Result<()> {
        self.0.Activate()
    }

    pub(crate) fn dispatch(&self, work: impl FnOnce() + Send + 'static) -> Result<()> {
        let work = Arc::new(Mutex::new(Some(work)));
        let handler = DispatchedHandler::new(move || {
            if let Some(work) = work
                .lock()
                .expect("UWP dispatcher callback mutex poisoned")
                .take()
            {
                work();
            }
        });
        self.0
            .Dispatcher()?
            .RunAsync(CoreDispatcherPriority::Normal, &handler)?;
        Ok(())
    }
}
