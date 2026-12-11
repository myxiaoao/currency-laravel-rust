use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::layer;
use tower_http::compression::CompressionLayer;

use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .routes(routes::status::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.append(layer(CompressionLayer::new()));
        })
}

pub fn create() -> Application {
    configure().create()
}
