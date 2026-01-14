REST API for querying timeseries energy data with aggregation and filtering.

a. Setup

1. Install Diesel CLI: `cargo install diesel_cli --no-default-features --features postgres`
2. Create database: `createdb timeseries_db` or run diesel database setup
3. Create `.env` file:

DATABASE_URL=postgres://username:password@localhost/timeseries_db

4. Run migrations: `diesel migration run`
5. Build: `cargo build --release`

b. Run

cargo run --release

Server starts on `http://localhost:8080`. Data loads from local Excel on first run.

c. API

GET /timeseries

Query data with optional aggregation and date filters.

| Parameter | Values |
|-----------|--------|
| aggregation | `Hourly`, `DayOfMonth`, `Monthly` |
| start_date | `YYYY-MM-DD` |
| end_date | `YYYY-MM-DD` |

Examples:
1 - http://localhost:8080/timeseries
2 - http://localhost:8080/timeseries?aggregation=Monthly
3 - http://localhost:8080/timeseries?aggregation=DayOfMonth&start_date=2025-01-01&end_date=2025-01-31

GET /history

Returns last 10 queries with filter and aggregation values.

d. Test

```bash
cargo test
```
