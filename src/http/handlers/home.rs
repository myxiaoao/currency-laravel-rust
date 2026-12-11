use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn show() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": laravel::config().app.name,
        "version": env!("CARGO_PKG_VERSION"),
        "endpoints": {
            "health": "GET /health",
            "latest_rates": "GET /api/latest?base=<CURRENCY>",
            "convert": "GET /api/convert?from=<FROM>&to=<TO>&amount=<AMOUNT>",
            "currencies": "GET /api/currencies",
        },
    }))
}
