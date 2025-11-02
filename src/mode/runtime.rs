//! Various implementations of execution modes. Each of these depends
//! on a feature, or you can implement one yourself if the provided modes
//! are insufficient.

#[cfg(feature = "async")]
mod r#async;
#[cfg(feature = "async")]
pub use r#async::Async;

#[cfg(feature = "blocking")]
mod blocking;
#[cfg(feature = "blocking")]
pub use blocking::Blocking;
