# Currency Converter API

A RESTful API for daily exchange rates and currency conversion, built on [Laravel for Rust](https://laravel.com/rust).

It fetches the European Central Bank's daily reference rates, caches them in Redis, and converts between any pair of the ~30 currencies the ECB publishes using exact decimal arithmetic.

This is a port of [currency-converter-api](https://github.com/myxiaoao/currency-converter-api) (Axum) to Laravel for Rust.

## Features

- Daily reference rates from the ECB, refreshed by the Laravel scheduler at 15:00 UTC
- Conversion between any two currencies through a direct cross rate, with no full rebase per request
- Rates quoted against any base currency
- Exact decimals (`laravel::numeric::Decimal`), never floating point
- Redis-backed cache through Laravel's cache API, with an in-memory store for tests
- Gzip compression, CORS for `/api/*`, structured JSON errors, and graceful shutdown from the framework

## Requirements

- Rust 1.99 or later
- Redis 7 or later (or Valkey)
- Optional: the [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli) for `laravel dev` and `laravel <command>`

## Getting started

### Docker Compose

```bash
docker compose up -d
```

This starts Redis, the API on `http://localhost:8000`, and a scheduler that refreshes the rates every day. The API loads today's rates when it starts.

### Running locally

```bash
cp .env.example .env
cargo run -- key:generate     # Sets APP_KEY in .env
cargo run -- rates:update     # Fetches today's rates from the ECB
cargo run                     # Serves the API on http://127.0.0.1:8000
```

With the Laravel CLI installed, `laravel dev` rebuilds and restarts the server as you edit, and `laravel rates:update` runs the command.

Run the scheduler in a second terminal so the rates stay current:

```bash
cargo run -- schedule:work
```

## API

### `GET /api/latest`

The latest rates, quoted against EUR unless you pass `base`.

| Parameter | Description |
| --- | --- |
| `base` | Optional. A currency code to quote the rates against, such as `USD`. |

```bash
curl "http://localhost:8000/api/latest?base=USD"
```

```json
{
  "date": "2024-12-04",
  "base": "USD",
  "rates": {
    "EUR": "0.9523809523809523809523809524",
    "GBP": "0.8095238095238095238095238095",
    "JPY": "150.6666666666666666666666666667"
  }
}
```

### `GET /api/convert`

Converts an amount from one currency to another.

| Parameter | Description |
| --- | --- |
| `from` | Required. The 3-letter code of the source currency. |
| `to` | Required. The 3-letter code of the target currency. |
| `amount` | Required. A non-negative decimal, such as `100.50`. |

```bash
curl "http://localhost:8000/api/convert?from=USD&to=EUR&amount=100.50"
```

```json
{
  "from": "USD",
  "to": "EUR",
  "amount": "100.50",
  "result": "95.7142857142857142857142857162",
  "rate": "0.9523809523809523809523809524",
  "date": "2024-12-04"
}
```

Currency codes are case-insensitive. Every number is a decimal string, so no precision is lost in JSON. Derived rates keep 28 decimal places, and `result` is exactly `amount × rate`.

### `GET /health`

Whether the rate cache is reachable, and the date of the stored rates.

```json
{ "status": "ok", "cache": "healthy", "last_update": "2024-12-04" }
```

### `GET /up`

Laravel's [health route](https://laravel.com/rust/docs/routing#the-health-route). It responds with `200` once the application has booted, so point load balancers here.

### `GET /`

The service's name, version, and endpoints.

### Errors

Errors are JSON with a `message`:

| Status | When |
| --- | --- |
| `400` | A query parameter is missing or invalid. The response lists each field under `errors`. |
| `404` | A currency isn't in the ECB's rates. |
| `503` | No rates have been fetched yet. |

```json
{
  "message": "The from field format is invalid. (and 1 more error)",
  "errors": {
    "from": ["The from field format is invalid."],
    "amount": ["The amount field is invalid."]
  }
}
```

## Configuration

Settings come from environment variables or `.env`. See `.env.example`.

| Variable | Description | Default |
| --- | --- | --- |
| `APP_ENV` | `local`, `production`, and so on | `production` |
| `APP_DEBUG` | Show error details. Keep it `false` in production. | `false` |
| `APP_URL` | The public URL. In production, Laravel only answers requests for this host and its subdomains. | |
| `SERVER_HOST` / `SERVER_PORT` | The address to listen on | `127.0.0.1` / `8000` |
| `REDIS_URL` | The Redis server | `redis://127.0.0.1:6379` |
| `REDIS_CACHE_DB` | The Redis database for the cache | `1` |
| `CACHE_STORE` | `redis`, or `memory` for a single process | `memory` |
| `ECB_URL` | The ECB daily feed | ECB's `eurofxref-daily.xml` |
| `LOG_LEVEL` | The log level | `info` |

## How it works

1. `rates:update` (`src/console/update_rates.rs`) downloads the ECB's XML feed, parses it (`src/services/ecb.rs`), and stores the rates in the cache for 30 days, so they outlive weekends and holidays.
2. The schedule in `src/console/mod.rs` runs `rates:update` every day at 15:00 UTC, shortly after the ECB publishes.
3. The handlers in `src/http/handlers/` read the cached rates and convert or rebase them with `ExchangeRates` (`src/support/exchange_rates.rs`).

The ECB quotes every rate against EUR. To convert USD to JPY, the API divides the two EUR rates: `rate = (EUR → JPY) / (EUR → USD)`, then `result = amount × rate`.

## Project layout

```
src/
├── app.rs                     # Routing and middleware
├── config/                    # CORS and the ECB config section
├── console/                   # The rates:update command and the schedule
├── http/handlers/             # rates, conversions, health, home
├── routes/
│   ├── api.rs                 # /api/latest, /api/convert
│   └── status.rs              # /, /health
├── services/ecb.rs            # ECB feed client and parser
├── support/exchange_rates.rs  # Rates, conversion, and rebasing
└── testing.rs                 # Test application overrides
tests/                         # Feature, command, and unit tests (#[laravel::test])
```

## Development

```bash
cargo test                          # Unit and feature tests, no Redis or network needed
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo run -- route:list             # List the routes
cargo run -- schedule:list          # List scheduled tasks
```

## Deployment

Build a release binary with `cargo build --release`, or use the `Dockerfile`. In production:

- Set `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL`, `APP_KEY`, `REDIS_URL`, and `CACHE_STORE=redis`.
- Listen on all interfaces with `SERVER_HOST=0.0.0.0` when running in a container.
- Run `rates:update` once on deploy, and run the scheduler with a cron entry (`* * * * * ./currency-converter-api schedule:run`) or a `schedule:work` process.

See Laravel's [deployment guide](https://laravel.com/rust/docs/deployment) for more.

## License

MIT. See [LICENSE](LICENSE).
