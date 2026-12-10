//! Host routes that put a middleware in front of a test request.

use laravel::foundation::ApplicationBuilder;
use laravel::http::IntoMiddleware;

/// Adds host routes that answer `200 ok` behind a middleware, so a test can send requests
/// through it.
///
/// A middleware has no public way to run alone, because `Next` cannot be built by hand. A host
/// route is the seam: send a request to it and assert on the response.
///
/// Each method calls `with_routing`, which adds routes after those of earlier calls, so the
/// methods can be chained and combined with the application's own `with_routing`.
pub trait HostsMiddleware: Sized {
    /// Adds `GET` and `POST` routes at `path` in the `web` group, behind the middleware.
    #[must_use]
    fn with_web_route<M>(self, path: &'static str, middleware: M) -> Self
    where
        M: IntoMiddleware + Clone + 'static;

    /// Adds `GET` and `POST` routes at `path` in the `api` group, behind the middleware.
    ///
    /// The framework prefixes the path with `/api`.
    #[must_use]
    fn with_api_route<M>(self, path: &'static str, middleware: M) -> Self
    where
        M: IntoMiddleware + Clone + 'static;
}

impl HostsMiddleware for ApplicationBuilder {
    fn with_web_route<M>(self, path: &'static str, middleware: M) -> Self
    where
        M: IntoMiddleware + Clone + 'static,
    {
        self.with_routing(move |routing, _| {
            routing.web(move |route| {
                add_routes(route, path, middleware);
            });
        })
    }

    fn with_api_route<M>(self, path: &'static str, middleware: M) -> Self
    where
        M: IntoMiddleware + Clone + 'static,
    {
        self.with_routing(move |routing, _| {
            routing.api(move |route| {
                add_routes(route, path, middleware);
            });
        })
    }
}

/// Adds the `GET` and `POST` host routes behind the middleware.
fn add_routes<M>(route: &mut laravel::routing::Router, path: &str, middleware: M)
where
    M: IntoMiddleware + Clone,
{
    route.get(path, ok).middleware(middleware.clone());
    route.post(path, ok).middleware(middleware);
}

/// Answers the host routes.
async fn ok() -> &'static str {
    "ok"
}
