//! Tests of the host routes added by `HostsMiddleware`.

mod common;

use common::HeaderMiddleware;
use laracrust_meta_testing::HostsMiddleware;
use laravel::Application;
use laravel::testing::prelude::*;

fn create() -> Application {
    common::configure()
        .with_web_route("/web-probe", HeaderMiddleware)
        .with_api_route("/api-probe", HeaderMiddleware)
        .create()
}

#[laravel::test(app = create)]
async fn web_route_runs_the_middleware_on_get_and_post(app: Application) {
    app.get("/web-probe")
        .await
        .assert_ok()
        .assert_see("ok")
        .assert_header("x-fixture", "1");
    app.post("/web-probe")
        .await
        .assert_ok()
        .assert_header("x-fixture", "1");
}

#[laravel::test(app = create)]
async fn api_route_runs_the_middleware_on_get_and_post(app: Application) {
    app.get("/api/api-probe")
        .await
        .assert_ok()
        .assert_see("ok")
        .assert_header("x-fixture", "1");
    app.post("/api/api-probe")
        .await
        .assert_ok()
        .assert_header("x-fixture", "1");
}

#[laravel::test(app = common::create)]
async fn routes_are_absent_without_the_trait_call(app: Application) {
    app.get("/web-probe").await.assert_not_found();
}
