use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::support::{Conversion, ExchangeRates};

#[laravel::query]
pub struct ConversionQuery {
    #[validate(regex(r"\A[A-Za-z]{3}\z"))]
    from: String,
    #[validate(regex(r"\A[A-Za-z]{3}\z"))]
    to: String,
    #[validate(min_value(0))]
    amount: Decimal,
}

pub async fn show(Query(query): Query<ConversionQuery>) -> laravel::Result<Json<Conversion>> {
    let rates = ExchangeRates::latest().await?;

    let conversion = rates.convert(
        &query.from.to_ascii_uppercase(),
        &query.to.to_ascii_uppercase(),
        query.amount,
    )?;

    Ok(Json(conversion))
}
