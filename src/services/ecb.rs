use std::collections::BTreeMap;

use laravel::http::client;
use laravel::numeric::Decimal;
use serde::Deserialize;

use crate::config::services::Ecb;
use crate::support::ExchangeRates;

/// Fetch today's reference rates, quoted against the euro, from the European Central Bank.
pub async fn daily_rates() -> laravel::Result<ExchangeRates> {
    let url = laravel::config().section::<Ecb>().url.clone();
    let response = client::get(url).ensure_successful().await?;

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

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<gesmes:Envelope xmlns:gesmes="http://www.gesmes.org/xml/2002-08-01" xmlns="http://www.ecb.int/vocabulary/2002-08-01/eurofxref">
    <Cube>
        <Cube time="2024-12-04">
            <Cube currency="USD" rate="1.0534"/>
            <Cube currency="JPY" rate="158.23"/>
            <Cube currency="GBP" rate="0.8345"/>
        </Cube>
    </Cube>
</gesmes:Envelope>"#;

    #[test]
    fn the_feed_parses_into_euro_rates() {
        let rates = parse(FEED).unwrap();

        assert_eq!(rates.date.to_string(), "2024-12-04");
        assert_eq!(rates.base, "EUR");
        assert_eq!(rates.rates.len(), 3);
        assert_eq!(rates.rates["USD"], "1.0534".parse().unwrap());
        assert_eq!(rates.rates["JPY"], "158.23".parse().unwrap());
        assert!(!rates.rates.contains_key("EUR"));
    }

    #[test]
    fn a_feed_with_a_bad_date_is_rejected() {
        let feed = FEED.replace("2024-12-04", "04/12/2024");

        assert!(matches!(parse(&feed), Err(FeedError::Date(_))));
    }

    #[test]
    fn a_feed_with_a_bad_rate_is_rejected() {
        let feed = FEED.replace("1.0534", "0");

        assert!(matches!(parse(&feed), Err(FeedError::Rate { currency, .. }) if currency == "USD"));
    }
}
