use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("CACHE_STORE", "memory"),
        // Pin tunables to their defaults so a developer's shell or .env can't change test outcomes...
        ("API_RATE_LIMIT", "60"),
        ("TRUSTED_PROXIES", ""),
        ("RATES_STALE_AFTER_DAYS", "3"),
    ])
}
