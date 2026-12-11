# Web API Services

Production Rust web APIs combine compile-time type safety with predictable
latency and low memory use. Configure the HTTP framework, middleware limits,
structured errors, database queries, telemetry, graceful shutdown, and container
builds before deployment.

## Crate stack

Select crates that integrate cleanly with the `tokio` async runtime and pure-Rust
TLS (`rustls`).

| Purpose | Crate | Notes |
|---------|-------|-------|
| HTTP framework | [`axum`](https://docs.rs/axum) | Default choice. Macro-free extractors and native `tower` middleware support. |
| High-throughput alternative | [`actix-web`](https://docs.rs/actix-web) | Thread-per-core runtime for specialized low-tail-latency workloads. |
| Middleware | [`tower`](https://docs.rs/tower) and [`tower-http`](https://docs.rs/tower-http) | Timeouts, body size limits, CORS, compression, and HTTP trace layers. |
| Database access | [`sqlx`](https://docs.rs/sqlx) | Async SQL with compile-time query checks and embedded migrations. |
| Telemetry | [`tracing`](https://docs.rs/tracing) and [`tracing-subscriber`](https://docs.rs/tracing-subscriber) | Structured JSON logs and span-aware async diagnostics. |
| OpenAPI specification | [`utoipa`](https://docs.rs/utoipa) | Derive OpenAPI schemas from Rust request and response structs. |
| Outbound HTTP client | [`reqwest`](https://docs.rs/reqwest) | Reqwest 0.13 defaults to rustls; share one `Client` across handlers. If disabling default features, enable `rustls` explicitly; use `ClientBuilder::tls_backend_rustls()` if another dependency can enable `native-tls`. |

## Application structure and shared state

Separate the service into clear layers so you can check domain logic without an
HTTP server.

- `routes` or `handlers`: Parse HTTP requests, validate inputs, and map domain
  results to HTTP responses.
- `domain` or `services`: Implement business rules with no dependency on HTTP
  types.
- `repositories`: Send database queries and external service calls.

Bundle shared resources such as the database pool and `reqwest::Client` in an
`AppState` struct. Pass `AppState` through the framework state extractor instead
of global variables.

## Middleware, limits, and graceful shutdown

Limit response creation time after headers are read, limit body size, and drain
in-flight requests during deployments. `TimeoutLayer` bounds only the service
response future after Hyper parses request headers—it does not protect against
clients that send incomplete request headers or bound a streaming response body
after headers are returned. Enforce header read timeouts at a reverse proxy.

Enable the example’s middleware features in `Cargo.toml`:

```toml
tower-http = { version = "0.7", features = ["trace", "compression-gzip", "timeout", "limit"] }
```

```rust
use axum::{routing::get, Router};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    limit::RequestBodyLimitLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

async fn health() -> &'static str {
    "ok"
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

pub async fn serve(addr: SocketAddr) -> std::io::Result<()> {
    let middleware = ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(RequestBodyLimitLayer::new(2 * 1024 * 1024))
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ));

    let app = Router::new()
        .route("/healthz", get(health))
        .layer(middleware);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
}
```

`ServiceBuilder` processes requests in the order shown: the body limit wraps the
timeout, and tracing observes responses from both. The timeout returns HTTP 408.
For total body transfer deadlines, consider tower-http’s `RequestBodyDeadlineLayer`
and `ResponseBodyDeadlineLayer`; they apply while bodies are polled, not while
reading headers. Set header read timeouts at the reverse proxy. Bound concurrent
requests at the proxy or, when using `Router::layer`, with one
`tower::limit::GlobalConcurrencyLimitLayer` (enable Tower’s `limit` feature).
Axum applies layers to routes separately; this layer shares its semaphore across
them. Configure backpressure and overload handling for the chosen placement.

Add explicit liveness (`/healthz`) and readiness (`/readyz`) endpoints. Make the
readiness endpoint check database connectivity with a short timeout.

## Structured errors (RFC 9457)

Do not call `unwrap` or `expect` in request handlers. Return a centralized error
enum that maps domain errors to [RFC 9457](https://datatracker.ietf.org/doc/html/rfc9457)
Problem Details (`application/problem+json`).

- Include `type`, `title`, `status`, and `detail` fields in client error
  responses. An omitted `type` defaults to `about:blank`; optional `instance`
  identifies a specific occurrence, and extension members can carry additional details.
- Record internal stack traces, SQL errors, and upstream failures in structured
  logs only. Never expose internal error strings to external callers.

## Database queries and offline CI builds

Use `sqlx::query!` and `sqlx::query_as!` to check SQL syntax and column types at
compile time.

1. Set explicit `max_connections`, `acquire_timeout`, and `idle_timeout` values
   on the connection pool.
2. Start `cargo sqlx prepare --workspace -- --all-targets` against a local database
   and commit the `.sqlx/` metadata directory.
3. Set `SQLX_OFFLINE=true` in CI and container builds so Cargo compiles without a
   live database connection.
4. Keep database migrations in `migrations/` and apply them in a controlled
   deployment step or startup hook.

SQLx 0.9 supports per-crate `sqlx.toml` configuration with the `sqlx-toml`
feature. For cached query metadata, `SQLX_OFFLINE_DIR` is searched before the
crate and workspace `.sqlx` directories. The `query*()` functions now accept
`impl SqlSafeStr`: literals work, while dynamic SQL requires an explicit
`AssertSqlSafe` wrapper. Review dynamic SQL carefully and bind untrusted values.

## Observability and security controls

- Write structured JSON logs with `tracing-subscriber` in production. Configure
  log levels with `RUST_LOG`.
- Propagate W3C Trace Context explicitly: register `opentelemetry_sdk`’s
  `TraceContextPropagator` globally, extract inbound headers with
  `opentelemetry-http`’s `HeaderExtractor`, and set the extracted context as the
  request span’s parent using `tracing-opentelemetry`. For outbound requests, use
  `reqwest-middleware` with `reqwest-tracing` and its matching [OpenTelemetry feature](https://docs.rs/crate/reqwest-tracing/0.7.1/features)
  to inject context, or inject it yourself. Align OpenTelemetry crate versions;
  the tracing bridge alone does not propagate headers.
- Validate authentication tokens, authorization scopes, and request schemas on
  every protected route.
- Configure strict CORS origins in `tower_http::cors::CorsLayer`. Do not allow
  wildcard origins with credentials.
- Protect cookie-authenticated state-changing routes from CSRF. Consider
  `tower_http::csrf::CsrfLayer` (feature `csrf`), which checks `Sec-Fetch-Site`
  and `Origin`; configure trusted origins narrowly and validate proxy host handling.
  It permits requests with neither header, so assess clients and add token-based
  protection if that fallback is unsuitable.
- Apply rate limits to authentication and write endpoints at the reverse proxy or
  middleware layer.
- Redact secrets, authorization headers, and personal data from logs and traces.

Refer to [Secure development lifecycle](secure-development.md) for threat models
and security verification.

See [OpenTelemetry for Rust Services](observability.md) for signal setup,
export failure tests, and instrumentation measurements.

## Testing web APIs

Test HTTP routers directly in memory without opening a network socket.

- Call `axum::Router` directly in integration tests with
  `tower::ServiceExt::oneshot`.
- Use ephemeral databases in CI (for example, test containers or per-test schemas)
  to check migrations and SQL queries.
- Add tests for unauthorized access, malformed JSON, oversized request bodies,
  and invalid query parameters. Make sure that each test returns the expected HTTP
  status code without a panic. Refer to
  [Never panic on untrusted input](testing.md#never-panic-on-untrusted-input).
- Generate and check the OpenAPI document in CI so API documentation stays in sync
  with route handlers.

## Container packaging and deployment

Use multi-stage container builds with [`cargo-chef`](https://github.com/LukeMathWalker/cargo-chef)
to cache dependency compilation separately from application source changes.

- Copy only the compiled binary into a minimal runtime image such as Distroless
  such as `gcr.io/distroless/cc-debian13:nonroot`. A `-slim` Debian image
  contains the same packages and vulnerabilities as the full image.
- Operate the container as a non-root user with a read-only root filesystem.
- Pin base images by SHA-256 digest in the `Dockerfile`.
- Scan container images with Trivy and publish a container SBOM and provenance
  attestation. Refer to [Security scanning](security-scanning.md) and
  [Release automation](releases.md).
- Keep the default seccomp profile of the container runtime. Do not use
  `--privileged`. If you deploy with systemd instead of containers, use a
  hardened unit. Refer to [Sandboxing and confinement](sandboxing.md).
- For multi-architecture images, Linux packages, and image signing, refer to
  [Packaging and distribution](packaging.md).

## Further reading

- [Axum documentation](https://docs.rs/axum)
- [Tower and tower-http documentation](https://docs.rs/tower-http)
- [SQLx documentation](https://docs.rs/sqlx)
- [Tracing documentation](https://docs.rs/tracing)
- [RFC 9457: Problem Details for HTTP APIs](https://datatracker.ietf.org/doc/html/rfc9457)
- [W3C Trace Context specification](https://www.w3.org/TR/trace-context/)
- [OWASP API Security Top 10](https://api-security.owasp.org/)
- [cargo-chef repository](https://github.com/LukeMathWalker/cargo-chef)
