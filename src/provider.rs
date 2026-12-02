//! The service provider: `LaravelDataServiceProvider`.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// Registers the [`DataConfig`](crate::DataConfig) section:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_data::DataServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DataServiceProvider;

impl ServiceProvider for DataServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
