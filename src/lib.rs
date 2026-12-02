//! Powerful data objects for Laravel Rust: a port of
//! [spatie/laravel-data](https://github.com/spatie/laravel-data). See the
//! [README](https://github.com/rivervo/laravel-data) for the guide.

mod config;
mod data;
mod lazy;
mod partials;
mod provider;
mod transform;

pub use crate::config::DataConfig;
pub use crate::data::{Data, DataCollection};
pub use crate::lazy::{Lazy, Optional};
pub use crate::partials::Partials;
pub use crate::provider::DataServiceProvider;
pub use crate::transform::Transformation;
