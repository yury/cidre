#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub mod surface;

#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub use surface::ComponentName as SurfComponentName;
#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub use surface::ComponentRange as SurfComponentRange;
#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub use surface::LockOpts as SurfLockOpts;
#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub use surface::Subsampling as SurfSubsampling;
#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub use surface::Surf;
#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
pub use surface::SurfId;

#[cfg(all(feature = "io_surface", not(target_os = "watchos")))]
#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {}

#[cfg(all(target_os = "macos", feature = "io_kit"))]
mod kit;
#[cfg(all(target_os = "macos", feature = "io_kit"))]
pub use kit::{Return, audio, hid};

/// Defines power management constants and keys used by both in-kernel and user space power management.
#[cfg(all(target_os = "macos", feature = "io_kit", feature = "io_pm"))]
pub use kit::pm;
