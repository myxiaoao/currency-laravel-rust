use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::support::{Conversion, ExchangeRates};

#[laravel::query]
pub struct NewConversion {
    #[validate(regex(r"\A[A-Za-z]{3}\z"))]
    from: String,
    #[validate(regex(r"\A[A-Za-z]{3}\z"))]
    to: String,
    #[validate(min_value(0))]
    amount: Decimal,
}

pub async fn show(Query(input): Query<NewConversion>) -> laravel::Result<Json<Conversion>> {
    let rates = ExchangeRates::latest().await?;

    let conversion = rates.convert(
        &input.from.to_ascii_uppercase(),
        &input.to.to_ascii_uppercase(),
        input.amount,
    )?;

    Ok(Json(conversion))
}
