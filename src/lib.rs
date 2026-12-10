//! Testing helpers for Laravel Rust package authors.
//!
//! Add the crate to `[dev-dependencies]`, build a test application with your service provider,
//! and assert what the provider registered with [`ProviderAssertions`].
//!
//! ```no_run
//! use laracrust_meta_testing::ProviderAssertions;
//! use laravel::Application;
//! use laravel::http::Method;
//!
//! # struct MyServiceProvider;
//! # impl laravel::foundation::ServiceProvider for MyServiceProvider {}
//! # async fn test() {
//! let app = Application::configure()
//!     .for_testing(env!("CARGO_MANIFEST_DIR"))
//!     .with_providers(|providers| {
//!         providers.add(MyServiceProvider);
//!     })
//!     .create();
//!
//! app.assert_has_route(Method::GET, "/inspire");
//! # }
//! ```

pub mod middleware;
pub mod provider;
pub mod validation;

pub use middleware::HostsMiddleware;
pub use provider::ProviderAssertions;
pub use validation::{PendingRule, rule};
