use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::support::ExchangeRates;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
    cache: &'static str,
    last_update: Option<Date>,
}

pub async fn show() -> Json<Health> {
    let (cache, last_update) = match ExchangeRates::cached().await {
        Ok(rates) => ("healthy", rates.map(|rates| rates.date)),
        Err(error) => {
            laravel::report(error);

            ("unhealthy", None)
        }
    };

    Json(Health {
        status: "ok",
        cache,
        last_update,
    })
}
