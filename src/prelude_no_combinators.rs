//! The [prelude](crate::prelude) without exported combinators to avoid
//! cluttering the global namespace.

pub use crate::{
    mode::Mode,
    task::{
        Task,
        TaskOptionExt,
        TaskResultExt,
    },
};
