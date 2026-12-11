use std::collections::BTreeMap;

use laravel::http::client::{self, Backoff};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Deserialize;

use crate::config::services::Ecb;
use crate::support::ExchangeRates;

pub async fn daily_rates() -> laravel::Result<ExchangeRates> {
    let url = laravel::config().section::<Ecb>().url.clone();
    let response = client::get(url)
        .ensure_successful()
        .timeout(4.seconds())
        .retry(3, Backoff::exponential(200.milliseconds()))
        .total_timeout(15.seconds())
        .await?;

    Ok(parse(&response.text())?)
}

#[derive(Debug, thiserror::Error)]
pub enum FeedError {
    #[error("the ECB feed isn't valid XML: {0}")]
    Xml(#[from] quick_xml::DeError),

    #[error("the ECB feed has an invalid date `{0}`")]
    Date(String),

    #[error("the ECB feed has an invalid rate `{rate}` for {currency}")]
    Rate { currency: String, rate: String },
}

pub fn parse(xml: &str) -> Result<ExchangeRates, FeedError> {
    let day = quick_xml::de::from_str::<Envelope>(xml)?.cube.day;

    let date = day.time.parse().map_err(|_| FeedError::Date(day.time.clone()))?;

    let rates = day
        .rates
        .into_iter()
        .map(|quote| {
            let rate = quote
                .rate
                .parse::<Decimal>()
                .ok()
                .filter(|rate| *rate > Decimal::from(0));

            match rate {
                Some(rate) => Ok((quote.currency.to_ascii_uppercase(), rate)),
                None => Err(FeedError::Rate {
                    currency: quote.currency,
                    rate: quote.rate,
                }),
            }
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;

    Ok(ExchangeRates {
        date,
        base: "EUR".to_owned(),
        rates,
    })
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "Cube")]
    cube: Cube,
}

#[derive(Deserialize)]
struct Cube {
    #[serde(rename = "Cube")]
    day: Day,
}

#[derive(Deserialize)]
struct Day {
    #[serde(rename = "@time")]
    time: String,
    #[serde(rename = "Cube", default)]
    rates: Vec<Quote>,
}

#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "@currency")]
    currency: String,
    #[serde(rename = "@rate")]
    rate: String,
}
