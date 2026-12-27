# Meta Testing

[![Latest Version on crates.io](https://img.shields.io/crates/v/laracrust-meta-testing.svg)](https://crates.io/crates/laracrust-meta-testing)
[![Documentation](https://docs.rs/laracrust-meta-testing/badge.svg)](https://docs.rs/laracrust-meta-testing)
[![Latest stable test run](https://github.com/Laracrust/MetaTesting/workflows/Tests/badge.svg)](https://github.com/Laracrust/MetaTesting/actions)
[![Codecov coverage](https://codecov.io/gh/Laracrust/MetaTesting/graph/badge.svg)](https://codecov.io/gh/Laracrust/MetaTesting)

Testing helpers for Laravel Rust package authors.

```rust
use laracrust_meta_testing::ProviderAssertions;
use laravel::http::Method;

#[laravel::test(app = common::create)]
async fn registers_its_route(app: laravel::Application) {
    app.assert_has_route(Method::GET, "/inspire");
}
```

## Keep this package free

[![](.github/assets/support.png)](https://github.com/sponsors/DarkGhostHunter)

Your support allows me to keep this package free, up-to-date and maintainable. Alternatively, you can **spread the word on social media**.

## Requirements

* Rust 1.99 or later (edition 2024)
* Laravel Rust 0.7 (`laravel-rust`)

## Installation

Add it to your `[dev-dependencies]`, never to `[dependencies]`:

```bash
cargo add --dev laracrust-meta-testing
```

This package has no service provider to register: it only holds test helpers.

### Cargo features

`assert_has_migration` needs a database, and Laravel Rust needs a driver to compile its `database` feature. Enable the same driver your application uses. Without one, `assert_has_migration` does not exist.

| Feature | Default | Enables |
|---|---|---|
| `sqlite` | No | `laravel-rust/database-sqlite` |
| `postgres` | No | `laravel-rust/database-postgres` |
| `mysql` | No | `laravel-rust/database-mysql` (MySQL and MariaDB) |

```bash
cargo add --dev laracrust-meta-testing --features sqlite
```

## Testing the service provider

`ProviderAssertions` is an extension trait on the test `Application`. Build the application with your provider, then assert what the provider registered. A failed assertion panics with a message that names the missing item and, where the framework exposes it, lists what exists.

```rust
use laracrust_meta_testing::ProviderAssertions;
use laravel::Application;
use laravel::http::Method;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(MyServiceProvider);
        })
        .create()
}

#[laravel::test(app = create)]
async fn registers_everything(app: Application) {
    app.assert_has_provider("MyServiceProvider");
    app.assert_has_route(Method::GET, "/inspire");
    app.assert_has_config::<MyConfig>();
    app.assert_has_service::<MyService>().await;
    app.assert_has_command("inspire").await;
    app.assert_has_scheduled("inspire").await;
    app.assert_has_view("my-package::welcome").await;
}
```

| Method | Asserts |
|---|---|
| `assert_has_provider(name)` | A provider with that type name, or full type path, is registered |
| `assert_has_route(method, path)` | A route answers the method at the path (a `GET` route also answers `HEAD`) |
| `assert_has_config::<S>()` | The configuration holds a section of type `S` |
| `assert_has_service::<T>()` | The container resolves `T`, so its factory runs and must succeed. `T` may be a trait object |
| `assert_has_command(name)` | A console command with that name exists |
| `assert_has_scheduled(command)` | A scheduled task runs that command or has that description |
| `assert_has_view("namespace::name")` | The view exists |
| `assert_has_migration(name)` | The migration is known to the application (needs a database feature) |

### Limits

* The framework has no public accessor for commands, scheduled tasks or migrations. `assert_has_command`, `assert_has_scheduled` and `assert_has_migration` run the built-in `list`, `schedule:list` and `migrate:status` commands and look for the name as a **substring** of their output. A longer name that contains yours also passes.
* `assert_has_view` needs the `minijinja` feature of `laravel-rust` enabled in your crate, for example in your `[dev-dependencies]`.
* `assert_has_migration` needs the application built with `.with_envs([("DATABASE_URL", "sqlite::memory:"), ("DB_MAX_CONNECTIONS", "1")]).refresh_database()`, so the migrations ran.
* `assert_has_route` matches the registered path literally, so pass the path as you registered it.

## Testing validation rules

`rule()` runs one `ValidationRule` through the framework's own `Rules::validate`, without an HTTP request. Use it inside a `#[laravel::test]` when the rule resolves services.

```rust
use laracrust_meta_testing::rule;

#[laravel::test(app = create)]
async fn accepts_even_numbers() {
    rule(EvenRule).assert_passes(4).await;
    rule(EvenRule).assert_fails(3).await;
    rule(EvenRule).assert_fails_with(3, "Must be even.").await;
    rule(EvenRule).assert_skips_missing().await;
}
```

| Method | Asserts |
|---|---|
| `assert_passes(value)` | The rule accepts the value |
| `assert_fails(value)` | The rule rejects the value |
| `assert_fails_with(value, message)` | The rule rejects the value with that exact message |
| `assert_skips_missing()` | The rule does not run, and so does not reject, when the field is absent |

The value is anything that is `Into<serde_json::Value>`. A literal such as `4`, `"text"` or `true` needs nothing more; to pass a `json!(..)` value, add `serde_json` to your own `[dev-dependencies]`.

## Testing middleware

A middleware cannot run alone, because `Next` has no public constructor. `HostsMiddleware` adds host routes to the application builder that answer `200 ok` behind your middleware; send requests to them and assert on the response.

```rust
use laracrust_meta_testing::HostsMiddleware;
use laravel::Application;
use laravel::testing::prelude::*;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_web_route("/probe", MyMiddleware)
        .with_api_route("/probe", MyMiddleware)
        .create()
}

#[laravel::test(app = create)]
async fn runs_the_middleware(app: Application) {
    app.get("/probe").await.assert_ok().assert_header("x-my", "1");
    app.post("/api/probe").await.assert_ok();
}
```

| Method | Adds |
|---|---|
| `with_web_route(path, middleware)` | `GET` and `POST` routes in the `web` group |
| `with_api_route(path, middleware)` | `GET` and `POST` routes in the `api` group, prefixed with `/api` |

The middleware must implement `IntoMiddleware`, `Clone` and `'static`, because the same value guards both methods. The methods call `with_routing`, which is additive, so they can be chained and mixed with your own `with_routing` calls.

## Differences from the PHP package

| PHP feature | Rust port | Reason |
|---|---|---|
| Service provider: `InteractsWithServiceProvider` trait, `assertHasServices()`, `assertHasSingletons()` | `ProviderAssertions` extension trait with `assert_has_provider`, `assert_has_service`, `assert_has_route`, `assert_has_config`, `assert_has_command`, `assert_has_scheduled`, `assert_has_view`, `assert_has_migration` | Rust tests have no base class to inherit from; the helpers are a trait and free functions. Container introspection is limited to resolving the type |
| Service provider: `assertHasAlias()`, `assertHasDriver()` | Omitted | No aliases or manager drivers in the framework |
| Service provider: `assertConfigMerged()` | `assert_has_config::<S>()` | Config is a typed section, not a merged file |
| Service provider: `assertPublishes()`, `assertPublishesMigrations()`, `assertHasTranslations()`, `assertHasBladeComponent()`, `assertHasBladeDirectives()`, `assertHasValidationRules()` | Omitted | No `vendor:publish`, no Blade, no named rule registry; none has a public accessor. Translations exist since 0.5 (`app.translations`), but this crate has no assertion for them |
| Service provider: `assertRouteByName()`, `assertRouteByUri()`, `assertRouteByAction()` | `assert_has_route(method, path)` | Routes are matched by method and path; there is no public accessor for names or actions |
| Service provider: macros, middleware aliases and middleware groups assertions | Omitted | Not in the framework, or no accessor |
| Services: `swap`-style and resolve helpers | Omitted | `app.resolve::<T>()` and `app.swap` already exist in the framework test API |
| Authorization: gate and policy assertions | Omitted | There are no gates; a policy is a plain function you call in a test |
| Casts: cast test helpers | Omitted | There is no cast system |
| Builder: query builder and scope helpers | Omitted | Scopes are plain functions |
| Validation: `PendingTestValidation` | `rule(rule)` returning `PendingRule`: `assert_passes`, `assert_fails`, `assert_fails_with`, `assert_skips_missing` | Typed rules replace string rules; the rule runs through `Rules::validate` |
| Pipelines: pipeline test helpers | Omitted | There is no `Pipeline` |
| Middleware: `PendingTestMiddleware` | `HostsMiddleware`: `with_web_route`, `with_api_route` | `Next` cannot be built by hand, so a middleware is tested through a host route |
| Form requests: form request test helpers | Omitted | `Validate::validate` already exists in the framework |

## Laravel Boost

This package ships a [Laravel Boost](https://laravel.com/docs/boost) guideline at `resources/boost/guidelines/core.md`, so AI agents know when to use each helper.

## Security

If you discover any security-related issues, please email darkghosthunter@gmail.com instead of using the issue tracker.

# License

This specific package version is licensed under the terms of the [MIT License](LICENSE), at the time of publishing.

[Laravel](https://laravel.com) is a Trademark of [Taylor Otwell](https://github.com/TaylorOtwell/). Copyright © 2011–2026 Laravel LLC.
