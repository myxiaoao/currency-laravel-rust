use laravel::prelude::*;

use crate::support::ExchangeRates;

#[laravel::query]
pub struct RateFilters {
    base: Option<String>,
}

pub async fn index(Query(filters): Query<RateFilters>) -> laravel::Result<Json<ExchangeRates>> {
    let rates = ExchangeRates::latest().await?;

    let rates = match filters.base {
        Some(base) => rates.rebase(&base.to_ascii_uppercase())?,
        None => rates,
    };

    Ok(Json(rates))
}
