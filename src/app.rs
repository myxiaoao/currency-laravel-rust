use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::layer;
use laravel::http::middleware::Throttle;
use tower_http::compression::CompressionLayer;

use crate::config::http::Http;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .routes(routes::status::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let http = config.section::<Http>();

            // Trusting an empty list would drop Laravel Cloud's default of trusting its own proxy...
            if !http.trusted_proxies.is_empty() {
                middleware.trust_proxies(&http.trusted_proxies);
            }

            let rate_limit = http.api_rate_limit;
            middleware.append(layer(CompressionLayer::new())).api(|api| {
                api.append(Throttle::per_minute(rate_limit));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
