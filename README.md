# beacon-api

Rust Axum API for the Beacon amateur-radio toolbox. It provides OAuth-based
business tokens, private QSO cloud sync, radio profile storage, static radio
reference data, calculation tools, OpenAPI documentation, and an embedded Vite
admin UI.

## Development

```bash
cp .env.example .env
cargo sqlx migrate run
cargo run
```

API docs:

- OpenAPI JSON: `http://localhost:3002/api-docs/openapi.json`
- Swagger UI: `http://localhost:3002/swagger-ui/`

The Vite admin app lives in `admin/` and is served from `admin/dist` by the
Rust service after `npm run build`.
