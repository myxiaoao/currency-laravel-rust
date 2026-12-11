use laravel::config::Section;
use laravel::prelude::*;

use crate::config::currency::Currency;
use crate::support::ExchangeRates;

#[laravel::query]
pub struct RateFilters {
    base: Option<String>,
}

pub async fn index(
    currency: Section<Currency>,
    Query(filters): Query<RateFilters>,
) -> laravel::Result<Json<ExchangeRates>> {
    let rates = ExchangeRates::latest().await?;

    let rates = match filters.base {
        Some(base) => rates.rebase(&base.to_ascii_uppercase(), currency.rounding)?,
        None => rates,
    };

    Ok(Json(rates))
}
