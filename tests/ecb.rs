use app::services::ecb::{self, FeedError};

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

#[laravel::test]
fn the_feed_parses_into_euro_rates() -> laravel::Result<()> {
    let rates = ecb::parse(FEED)?;

    assert_eq!(rates.date.to_string(), "2024-12-04");
    assert_eq!(rates.base, "EUR");
    assert_eq!(rates.rates.len(), 3);
    assert_eq!(rates.rates["USD"], "1.0534".parse()?);
    assert_eq!(rates.rates["JPY"], "158.23".parse()?);
    assert!(!rates.rates.contains_key("EUR"));

    Ok(())
}

#[laravel::test]
fn a_feed_with_a_bad_date_is_rejected() {
    let feed = FEED.replace("2024-12-04", "04/12/2024");

    assert!(matches!(ecb::parse(&feed), Err(FeedError::Date(_))));
}

#[laravel::test]
fn a_feed_with_a_bad_rate_is_rejected() {
    let feed = FEED.replace("1.0534", "0");

    assert!(matches!(ecb::parse(&feed), Err(FeedError::Rate { currency, .. }) if currency == "USD"));
}
