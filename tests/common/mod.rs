//! Shared test application and fixture service provider for the `laracrust-meta-testing` suites.

#![allow(dead_code)]

use laravel::Application;
use laravel::config::{Config, Env};
use laravel::console::{Console, command};
use laravel::container::Registrar;
use laravel::foundation::{ApplicationBuilder, ServiceProvider};

#[cfg(feature = "sqlite")]
laravel::db::migrations!(fn migrations = "tests/fixtures/migrations");

/// A configuration section that the fixture provider sets.
#[derive(Debug, Clone)]
pub struct FixtureConfig {
    /// Text the fixture command prints.
    pub greeting: String,
}

/// A service that the fixture provider registers as a singleton.
#[derive(Debug)]
pub struct Greeter;

/// A trait that the fixture provider never registers.
pub trait Unregistered: Send + Sync {}

/// Prints the configured greeting.
#[command("fixture:greet")]
pub async fn greet(console: &mut Console) {
    console.line("Hello from the fixture command.");
}

/// A service provider that registers one item of everything [`ProviderAssertions`] checks.
///
/// [`ProviderAssertions`]: laracrust_meta_testing::ProviderAssertions
pub struct FixtureServiceProvider;

impl ServiceProvider for FixtureServiceProvider {
    /// Sets the [`FixtureConfig`] section.
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(FixtureConfig {
            greeting: "hello".to_owned(),
        });
    }

    /// Registers the route, the command, the singleton, the view namespace, the scheduled
    /// command and, with a database, the migration.
    fn register(&self, app: &mut Registrar) {
        app.routing().web(|route| {
            route.get("/fixture", fixture);
        });

        app.discover(env!("CARGO_CRATE_NAME"));
        app.singleton(|_| async { Ok(Greeter) });
        app.views()
            .namespace("fixture", laravel::embed!("tests/fixtures/views"));
        app.schedule().command("fixture:greet").daily();

        #[cfg(feature = "sqlite")]
        app.migrations().add(migrations());
    }
}

/// Answers the fixture route.
async fn fixture() -> &'static str {
    "fixture"
}

/// Returns a test application builder with the fixture provider.
pub fn configure() -> ApplicationBuilder {
    let builder = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(FixtureServiceProvider);
        });

    #[cfg(feature = "sqlite")]
    let builder = builder
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("DB_MAX_CONNECTIONS", "1"),
        ])
        .refresh_database();

    builder
}

/// Builds the default test application.
pub fn create() -> Application {
    configure().create()
}
