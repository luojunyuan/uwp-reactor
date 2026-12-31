//! Declarative components for Windows.UI.Xaml applications.

pub use windows_core::Error;
pub type Result<T, E = Error> = std::result::Result<T, E>;
mod application;
mod component;
mod declaration;
mod generated;
mod ir;
mod native;
mod reconcile;
mod reference;
mod sealed {
    pub trait PayloadCallback<T> {}
    pub trait Sealed {}
    pub trait UnitCallback {}
}
mod window;

use std::any::*;
use std::cell::*;
use std::collections::*;
use std::fmt;
use std::marker::PhantomData;
use std::mem::size_of;
use std::path::Path;
use std::rc::{Weak, *};
use std::sync::atomic::*;
use std::sync::{Weak as SyncWeak, *};
use std::time::*;

pub use application::*;
pub(crate) use sealed::Sealed;

pub use component::*;
pub use declaration::*;
use generated::*;
use ir::*;
pub use native::App;
#[cfg(feature = "winui2")]
pub use native::AppOptions;
use native::*;
use reconcile::*;
pub use reference::*;
pub use window::*;
pub use windows_time::{DateTime, TimeSpan};

#[cfg(test)]
mod tests;
