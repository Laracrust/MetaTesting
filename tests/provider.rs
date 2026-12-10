//! Tests of [`ProviderAssertions`] against the fixture provider.

mod common;

use common::{FixtureConfig, Greeter, Unregistered};
use laracrust_meta_testing::ProviderAssertions;
use laravel::Application;
use laravel::http::Method;

struct MissingConfig;

#[laravel::test(app = common::create)]
async fn has_provider_passes_for_a_registered_provider(app: Application) {
    app.assert_has_provider("FixtureServiceProvider");
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "have the provider `MissingProvider`, but it has: ")]
async fn has_provider_panics_for_a_missing_provider(app: Application) {
    app.assert_has_provider("MissingProvider");
}

#[laravel::test(app = common::create)]
async fn has_route_passes_with_or_without_leading_slash(app: Application) {
    app.assert_has_route(Method::GET, "/fixture");
    app.assert_has_route(Method::GET, "fixture");
    app.assert_has_route(Method::HEAD, "/fixture");
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "have the route `POST /fixture`, but it has:")]
async fn has_route_panics_for_another_method(app: Application) {
    app.assert_has_route(Method::POST, "/fixture");
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "have the route `GET /missing`, but it has:")]
async fn has_route_panics_for_another_path(app: Application) {
    app.assert_has_route(Method::GET, "/missing");
}

#[laravel::test(app = common::create)]
async fn has_config_passes_for_a_set_section(app: Application) {
    app.assert_has_config::<FixtureConfig>();
}

#[laravel::test(app = common::create)]
#[should_panic(
    expected = "have the config section `provider::MissingConfig`, but no provider set it"
)]
async fn has_config_panics_for_a_missing_section(app: Application) {
    app.assert_has_config::<MissingConfig>();
}

#[laravel::test(app = common::create)]
async fn has_service_passes_for_a_registered_service(app: Application) {
    app.assert_has_service::<Greeter>().await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "resolve the service `dyn provider::common::Unregistered`")]
async fn has_service_panics_for_an_unregistered_service(app: Application) {
    app.assert_has_service::<dyn Unregistered>().await;
}

#[laravel::test(app = common::create)]
async fn has_command_passes_for_a_registered_command(app: Application) {
    app.assert_has_command("fixture:greet").await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "have the command `fixture:missing`, but `list` shows:")]
async fn has_command_panics_for_a_missing_command(app: Application) {
    app.assert_has_command("fixture:missing").await;
}

#[laravel::test(app = common::create)]
async fn has_scheduled_passes_for_a_scheduled_command(app: Application) {
    app.assert_has_scheduled("fixture:greet").await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "schedule `fixture:missing`, but `schedule:list` shows:")]
async fn has_scheduled_panics_for_an_unscheduled_command(app: Application) {
    app.assert_has_scheduled("fixture:missing").await;
}

#[laravel::test(app = common::create)]
async fn has_view_passes_for_a_registered_view(app: Application) {
    app.assert_has_view("fixture::hello").await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "have the view `fixture::missing`")]
async fn has_view_panics_for_a_missing_view(app: Application) {
    app.assert_has_view("fixture::missing").await;
}

#[cfg(feature = "sqlite")]
#[laravel::test(app = common::create)]
async fn has_migration_passes_for_a_registered_migration(app: Application) {
    app.assert_has_migration("0000_00_00_000000_create_fixture_table")
        .await;
}

#[cfg(feature = "sqlite")]
#[laravel::test(app = common::create)]
#[should_panic(expected = "have the migration `0001_missing`, but `migrate:status` shows:")]
async fn has_migration_panics_for_a_missing_migration(app: Application) {
    app.assert_has_migration("0001_missing").await;
}
