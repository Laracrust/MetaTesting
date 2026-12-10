# Testing Laravel Rust packages

- Use `laracrust_meta_testing` to test a Laravel Rust package. Add it under `[dev-dependencies]` only; it has no service provider and no config.
- To check what a service provider registered, import `ProviderAssertions` and call it on the test `Application`. Methods: `assert_has_provider`, `assert_has_route`, `assert_has_config::<S>()`, `assert_has_service::<T>().await`, `assert_has_command`, `assert_has_scheduled`, `assert_has_view("namespace::name")` and, with a `sqlite`, `postgres` or `mysql` feature, `assert_has_migration`. Never write these checks by hand.

```rust
use laracrust_meta_testing::ProviderAssertions;
use laravel::http::Method;

#[laravel::test(app = create)]
async fn registers_its_parts(app: laravel::Application) {
    app.assert_has_route(Method::GET, "/inspire");
    app.assert_has_service::<MyService>().await;
}
```

- `assert_has_command`, `assert_has_scheduled` and `assert_has_migration` search the output of `list`, `schedule:list` and `migrate:status` for the name as a substring. `assert_has_view` needs the `minijinja` feature of `laravel-rust` in the crate. A migration assertion needs `.with_envs([("DATABASE_URL", "sqlite::memory:"), ("DB_MAX_CONNECTIONS", "1")]).refresh_database()` on the builder.
- To test one validation rule without an HTTP request, use `rule(MyRule)` inside a `#[laravel::test]`: `assert_passes(value)`, `assert_fails(value)`, `assert_fails_with(value, "message")` and `assert_skips_missing()`. Values are `Into<serde_json::Value>`; add `serde_json` to the dev-dependencies to pass `json!(..)`.

```rust
use laracrust_meta_testing::rule;

rule(EvenRule).assert_passes(4).await;
rule(EvenRule).assert_fails_with(3, "Must be even.").await;
```

- To test a middleware, import `HostsMiddleware` and add host routes to the builder: `with_web_route(path, middleware)` and `with_api_route(path, middleware)` (the latter is prefixed with `/api`). Each answers `200 ok` on `GET` and `POST`. The middleware must be `IntoMiddleware + Clone + 'static`. Then send requests with `app.get(..)` and assert on the response.

```rust
use laracrust_meta_testing::HostsMiddleware;

let app = common::configure().with_web_route("/probe", MyMiddleware).create();
app.get("/probe").await.assert_ok();
```

- Do not look for helpers for gates, casts, query scopes, pipelines or form requests: they do not exist because the framework has no counterpart or its own test API covers them (`app.resolve`, `app.swap`, `Validate::validate`).
