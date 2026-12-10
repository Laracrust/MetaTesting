//! Assertions about what a service provider registered in a test application.

use laravel::Application;
use laravel::http::Method;
use laravel::testing::MakesConsoleRequests;

/// Assertions about what a service provider registered in a test application.
///
/// Each assertion panics when the item is missing, with a message that names it and lists what
/// the application has where the framework exposes that list. Build the application with
/// `Application::configure().for_testing(..)` and the provider under test.
///
/// The assertions on commands, scheduled tasks and migrations run the framework's own `list`,
/// `schedule:list` and `migrate:status` commands, because the framework has no public accessor
/// for those registries, and look for the name in the command's output.
// The trait is public, but only this crate implements it, so callers never name its futures.
#[allow(
    async_fn_in_trait,
    reason = "the trait is sealed in practice: only `Application` implements it"
)]
pub trait ProviderAssertions {
    /// Asserts that a service provider with this type name is registered.
    ///
    /// The name is the provider's full type path, or only its type name, such as
    /// `MyServiceProvider`.
    ///
    /// # Panics
    ///
    /// Panics when no registered provider has that name.
    #[track_caller]
    fn assert_has_provider(&self, name: &str);

    /// Asserts that a route answers `method` at `path`.
    ///
    /// A `GET` route also answers `HEAD`. The leading slash of `path` is optional.
    ///
    /// # Panics
    ///
    /// Panics when no route matches both.
    #[track_caller]
    fn assert_has_route(&self, method: Method, path: &str);

    /// Asserts that the configuration holds a section of type `S`.
    ///
    /// # Panics
    ///
    /// Panics when no provider or application set that section.
    #[track_caller]
    fn assert_has_config<S: Send + Sync + 'static>(&self);

    /// Asserts that the container resolves a service registered as `T`.
    ///
    /// The service is built, so a factory that fails also fails the assertion.
    ///
    /// # Panics
    ///
    /// Panics when no service is registered as `T` or its factory fails.
    async fn assert_has_service<T: ?Sized + Send + Sync + 'static>(&self);

    /// Asserts that a console command with this name is registered.
    ///
    /// # Panics
    ///
    /// Panics when the `list` command does not show the name.
    async fn assert_has_command(&self, name: &str);

    /// Asserts that a scheduled task runs this command, or has this description.
    ///
    /// # Panics
    ///
    /// Panics when the `schedule:list` command does not show it.
    async fn assert_has_scheduled(&self, command: &str);

    /// Asserts that a view exists, such as `"namespace::name"`.
    ///
    /// The application needs a view engine, so enable the `minijinja` feature of `laravel-rust`.
    ///
    /// # Panics
    ///
    /// Panics when the view finder cannot find the view.
    async fn assert_has_view(&self, name: &str);

    /// Asserts that a migration with this name is known to the application.
    ///
    /// Build the application with `.refresh_database()` so the migrations ran.
    ///
    /// # Panics
    ///
    /// Panics when the `migrate:status` command does not show the name.
    #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
    async fn assert_has_migration(&self, name: &str);
}

impl ProviderAssertions for Application {
    fn assert_has_provider(&self, name: &str) {
        let names: Vec<&str> = self.providers().names().collect();

        // The framework reports the full type path, such as `my_crate::MyServiceProvider`.
        let found = names
            .iter()
            .any(|full| *full == name || full.rsplit("::").next() == Some(name));

        assert!(
            found,
            "expected the application to have the provider `{name}`, but it has: {}",
            names.join(", ")
        );
    }

    fn assert_has_route(&self, method: Method, path: &str) {
        let wanted = path.trim_start_matches('/');
        let routes = self.routes();

        let found = routes.iter().any(|route| {
            route.uri.trim_start_matches('/') == wanted
                && route
                    .methods
                    .iter()
                    .any(|candidate| candidate == method.as_str())
        });

        assert!(
            found,
            "expected the application to have the route `{method} {path}`, but it has:\n{}",
            routes
                .iter()
                .map(|route| format!("{} {}", route.methods.join("|"), route.uri))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    fn assert_has_config<S: Send + Sync + 'static>(&self) {
        assert!(
            self.config().get::<S>().is_some(),
            "expected the application to have the config section `{}`, but no provider set it",
            std::any::type_name::<S>()
        );
    }

    async fn assert_has_service<T: ?Sized + Send + Sync + 'static>(&self) {
        let resolved = self
            .scope(async || laravel::resolve::<T>().await.map(drop))
            .await;

        if let Err(error) = resolved {
            panic!(
                "expected the application to resolve the service `{}`, but it failed: {error:#}",
                std::any::type_name::<T>()
            );
        }
    }

    async fn assert_has_command(&self, name: &str) {
        let listing = self.command("list").await;

        assert!(
            listing.output().contains(name),
            "expected the application to have the command `{name}`, but `list` shows:\n{}",
            listing.output()
        );
    }

    async fn assert_has_scheduled(&self, command: &str) {
        let listing = self.command("schedule:list").await;

        assert!(
            listing.output().contains(command),
            "expected the application to schedule `{command}`, but `schedule:list` shows:\n{}",
            listing.output()
        );
    }

    async fn assert_has_view(&self, name: &str) {
        let exists = self.scope(async || laravel::view::exists(name)).await;

        assert!(
            exists,
            "expected the application to have the view `{name}`, but the view finder cannot find it \
             (is its namespace registered, and does the application have a view engine?)"
        );
    }

    #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
    async fn assert_has_migration(&self, name: &str) {
        let status = self.command("migrate:status").await;

        assert!(
            status.output().contains(name),
            "expected the application to have the migration `{name}`, but `migrate:status` shows:\n{}\n{}",
            status.output(),
            status.error_output()
        );
    }
}
