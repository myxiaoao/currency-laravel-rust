use laravel::config::Section;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::config::rates::Rates;
use crate::support::ExchangeRates;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
    cache: &'static str,
    last_update: Option<Date>,
    stale: bool,
}

pub async fn show(config: Section<Rates>) -> Json<Health> {
    let (cache, rates) = match ExchangeRates::cached().await {
        Ok(rates) => ("healthy", rates),
        Err(error) => {
            laravel::report(error);

            ("unhealthy", None)
        }
    };

    Json(Health {
        status: "ok",
        cache,
        stale: rates
            .as_ref()
            .is_none_or(|rates| rates.is_stale(config.stale_after_days)),
        last_update: rates.map(|rates| rates.date),
    })
}
