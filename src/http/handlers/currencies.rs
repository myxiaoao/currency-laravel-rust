use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::support::ExchangeRates;

#[derive(Serialize)]
pub struct Currencies {
    date: Date,
    base: String,
    currencies: Vec<String>,
}

pub async fn index() -> laravel::Result<Json<Currencies>> {
    let rates = ExchangeRates::latest().await?;

    Ok(Json(Currencies {
        date: rates.date,
        currencies: rates.currencies(),
        base: rates.base,
    }))
}
