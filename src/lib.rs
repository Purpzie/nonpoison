#![forbid(unsafe_code)]
#![allow(clippy::tabs_in_doc_comments)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

mod condvar;
mod mutex;
mod rwlock;
pub use crate::{condvar::*, mutex::*, rwlock::*};
