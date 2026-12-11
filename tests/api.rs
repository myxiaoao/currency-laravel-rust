use std::collections::BTreeMap;

use laravel::testing::prelude::*;

use app::support::ExchangeRates;

async fn store_rates() -> laravel::Result<()> {
    ExchangeRates {
        date: "2024-12-04".parse()?,
        base: "EUR".to_owned(),
        rates: BTreeMap::from([
            ("USD".to_owned(), "1.05".parse()?),
            ("GBP".to_owned(), "0.85".parse()?),
            ("JPY".to_owned(), "158.2".parse()?),
        ]),
    }
    .remember()
    .await
}

#[laravel::test]
async fn the_root_lists_the_endpoints(app: Application) {
    app.get("/").await.assert_ok().assert_json(
        json!({ "status": "ok", "endpoints": { "convert": "GET /api/convert?from=<FROM>&to=<TO>&amount=<AMOUNT>" } }),
    );
}

#[laravel::test]
async fn the_health_check_reports_the_last_update(app: Application) -> laravel::Result<()> {
    app.get("/health")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "status": "ok", "cache": "healthy", "last_update": null }));

    store_rates().await?;

    app.get("/health").await.assert_json_path("last_update", "2024-12-04");

    Ok(())
}

#[laravel::test]
async fn latest_rates_are_quoted_against_the_euro(app: Application) -> laravel::Result<()> {
    store_rates().await?;

    app.get("/api/latest").await.assert_ok().assert_exact_json(json!({
        "date": "2024-12-04",
        "base": "EUR",
        "rates": { "GBP": "0.85", "JPY": "158.2", "USD": "1.05" },
    }));

    Ok(())
}

#[laravel::test]
async fn latest_rates_may_use_another_base(app: Application) -> laravel::Result<()> {
    store_rates().await?;

    app.get("/api/latest?base=usd")
        .await
        .assert_ok()
        .assert_json_path("base", "USD")
        .assert_json_path("rates.EUR", "0.9523809523809523809523809524")
        .assert_json_path("rates.JPY", "150.6666666666666666666666666667")
        .assert_json_missing_path("rates.USD");

    Ok(())
}

#[laravel::test]
async fn latest_rates_reject_an_unknown_base(app: Application) -> laravel::Result<()> {
    store_rates().await?;

    app.get("/api/latest?base=XXX")
        .await
        .assert_not_found()
        .assert_json(json!({ "message": "Currency code 'XXX' not found in exchange rates" }));

    Ok(())
}

#[laravel::test]
async fn amounts_are_converted_with_the_cross_rate(app: Application) -> laravel::Result<()> {
    store_rates().await?;

    app.get("/api/convert?from=usd&to=EUR&amount=100.50")
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "from": "USD",
            "to": "EUR",
            "amount": "100.50",
            "result": "95.7142857142857142857142857162",
            "rate": "0.9523809523809523809523809524",
            "date": "2024-12-04",
        }));

    Ok(())
}

#[laravel::test]
async fn conversions_validate_their_query(app: Application) -> laravel::Result<()> {
    store_rates().await?;

    app.get("/api/convert?from=US&to=EUR&amount=-1")
        .await
        .assert_bad_request()
        .assert_invalid(&["from", "amount"])
        .assert_valid(&["to"]);

    app.get("/api/convert?from=USD&to=EUR")
        .await
        .assert_bad_request()
        .assert_invalid(&["amount"]);

    Ok(())
}

#[laravel::test]
async fn conversions_reject_an_unknown_currency(app: Application) -> laravel::Result<()> {
    store_rates().await?;

    app.get("/api/convert?from=USD&to=XXX&amount=1")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn nothing_is_served_before_the_first_update(app: Application) {
    app.get("/api/latest")
        .await
        .assert_status(503)
        .assert_json(json!({ "message": "No exchange rates available. Please try again later." }));

    app.get("/api/convert?from=USD&to=EUR&amount=1")
        .await
        .assert_status(503);
}
