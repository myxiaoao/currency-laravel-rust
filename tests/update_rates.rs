use laravel::http::client;
use laravel::testing::prelude::*;

use app::support::ExchangeRates;

const FEED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<gesmes:Envelope xmlns:gesmes="http://www.gesmes.org/xml/2002-08-01" xmlns="http://www.ecb.int/vocabulary/2002-08-01/eurofxref">
    <Cube>
        <Cube time="2024-12-04">
            <Cube currency="USD" rate="1.0534"/>
            <Cube currency="JPY" rate="158.23"/>
        </Cube>
    </Cube>
</gesmes:Envelope>"#;

#[laravel::test]
async fn the_command_stores_the_ecb_rates(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ecb.europa.eu/*", FEED).prevent_stray_requests();

    app.command("rates:update")
        .await
        .assert_successful()
        .assert_error_output_contains("Stored 2 exchange rates for 2024-12-04.");

    http.assert_sent_count(1);

    let rates = ExchangeRates::cached().await?.expect("the rates were stored");
    assert_eq!(rates.base, "EUR");
    assert_eq!(rates.rates["USD"], "1.0534".parse()?);

    Ok(())
}

#[laravel::test]
async fn the_command_fails_when_the_ecb_is_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("ecb.europa.eu/*", 503);

    app.command("rates:update").await.assert_failed();

    assert!(ExchangeRates::cached().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_command_retries_a_transient_ecb_failure(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ecb.europa.eu/*", client::sequence().push(500).push(FEED));

    app.command("rates:update").await.assert_successful();

    http.assert_sent_count(2);
    assert!(ExchangeRates::cached().await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_command_gives_up_after_repeated_ecb_failures(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ecb.europa.eu/*", 503);

    app.command("rates:update").await.assert_failed();

    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test]
async fn rates_update_is_scheduled_hourly(app: Application) {
    app.command("schedule:list --json")
        .await
        .assert_successful()
        .assert_output_contains("rates:update")
        .assert_output_contains("0 * * * *");
}
