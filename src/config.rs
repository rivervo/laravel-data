//! The package's settings: `config/data.php`.

use laravel::config::Section;

/// The package's settings: `config/data.php`.
#[derive(Debug, Clone, Section)]
pub struct DataConfig {
    /// The key responses are wrapped in, such as `data`: `wrap`. `None` doesn't wrap.
    pub wrap: Option<String>,
}

/// The application's settings, or the defaults outside an application.
pub(crate) fn current() -> DataConfig {
    if laravel::context::Context::current().is_none() {
        return DataConfig::default();
    }

    laravel::config().get::<DataConfig>().cloned().unwrap_or_default()
}
