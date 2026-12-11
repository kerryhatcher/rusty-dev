---
name: rust-web-api
description: Production Rust web API and backend service development with Axum, Tower, SQLx, Tracing, OpenAPI (utoipa), and cargo-chef containers. Use when building Rust HTTP APIs, configuring tower-http middleware limits and graceful shutdown, returning RFC 9457 Problem Details errors, setting up SQLx offline builds, writing in-memory router tests, or hardening Dockerfiles.
license: MIT
metadata:
  author: kerryhatcher
  repository: https://github.com/kerryhatcher/rusty-dev
---

# Rust Web API Services

Build predictable, low-latency, observable, and hardened HTTP API services in Rust. Pair with `rust-dev` for general Cargo, lint, MSRV, testing, and supply-chain standards.

The full guide is [web-api.md](https://github.com/kerryhatcher/rusty-dev/blob/main/web-api.md). It has more detail than this skill. Installed skills cannot read the repository files, so use the link.

## Recommended Crate Stack

Standardize on `tokio` and pure-Rust TLS (`rustls`):

| Purpose | Crate | Guidance |
|---------|-------|----------|
| HTTP framework | `axum` | Default choice; macro-free extractors and native `tower` middleware. |
| High-throughput alternative | `actix-web` | Thread-per-core runtime for specialized low-tail-latency workloads. |
| Middleware | `tower`, `tower-http` | Timeouts, request body limits, CORS, compression, and HTTP tracing. |
| Database access | `sqlx` | Async SQL with compile-time query verification and embedded migrations. |
| Telemetry | `tracing`, `tracing-subscriber` | Structured JSON logs and span-aware async diagnostics. |
| OpenAPI | `utoipa` | Derive OpenAPI specs directly from Rust request/response types. |
| Outbound HTTP | `reqwest` | Reqwest 0.13 defaults to rustls; share one `Client` in state. If disabling default features, enable `rustls` explicitly; use `ClientBuilder::tls_backend_rustls()` if another dependency can enable `native-tls`. |

## Layered Architecture and Shared State

Keep HTTP concerns isolated so domain logic can be tested without a server:

- `routes` / `handlers`: Extract and validate HTTP inputs; map domain results to HTTP responses.
- `domain` / `services`: Business rules with no dependency on HTTP types.
- `repositories`: Database queries and external API calls.

Bundle shared resources (DB pool, `reqwest::Client`, config) in an `AppState` struct passed via Axum's `State` extractor—never global statics.

## Middleware Limits, Health Checks, and Graceful Shutdown

Limit response creation time after headers are read, limit body size, and drain in-flight requests during deploys. `TimeoutLayer` bounds only the service response future after Hyper parses request headers—it does not protect against incomplete request headers (slowloris) or bound a streaming response body after headers are returned. Enforce header read timeouts at a reverse proxy.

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

- Expose separate liveness (`/healthz`) and readiness (`/readyz`) endpoints; `/readyz` should probe database connectivity with a short timeout.

## Structured Errors (RFC 9457)

- **Never call `unwrap` or `expect` in request handlers.**
- Return a centralized error enum implementing `IntoResponse` that serializes **RFC 9457 Problem Details** (`Content-Type: application/problem+json`) with `type`, `title`, `status`, and `detail`. An omitted `type` defaults to `about:blank`; optional `instance` identifies an occurrence, and extension members carry additional details.
- Log internal stack traces, SQL errors, and upstream failures with `tracing` only—never leak internal error messages to clients.

## Database Queries and Offline CI Builds (`sqlx`)

Use `sqlx::query!` and `sqlx::query_as!` for compile-time SQL and type checking:

1. Configure explicit `max_connections`, `acquire_timeout`, and `idle_timeout` on the pool.
2. Generate and commit offline metadata against a local database:
   ```bash
   cargo sqlx prepare --workspace -- --all-targets
   ```
   Commit the `.sqlx/` directory.
3. Set `SQLX_OFFLINE=true` in CI and container builds so compilation succeeds without a live DB.
4. Keep migrations in `migrations/` and run them in a controlled deployment step or startup hook.

SQLx 0.9 supports per-crate `sqlx.toml` configuration with the `sqlx-toml`
feature. For cached query metadata, `SQLX_OFFLINE_DIR` is searched before the
crate and workspace `.sqlx` directories. The `query*()` functions now accept
`impl SqlSafeStr`: literals work, while dynamic SQL requires an explicit
`AssertSqlSafe` wrapper. Review dynamic SQL carefully and bind untrusted values.

## Observability and Security Controls

- Emit structured JSON logs with `tracing-subscriber` in production, controlled by `RUST_LOG`.
- Propagate W3C Trace Context explicitly: register `opentelemetry_sdk`’s `TraceContextPropagator` globally, extract inbound headers using `opentelemetry-http`’s `HeaderExtractor`, and set that context as the request span’s parent using `tracing-opentelemetry`. For outbound requests, use `reqwest-middleware` with `reqwest-tracing` and its matching [OpenTelemetry feature](https://docs.rs/crate/reqwest-tracing/0.7.1/features) to inject context, or inject it yourself. Align OpenTelemetry crate versions; the tracing bridge alone does not propagate headers.
- Validate auth tokens, authorization scopes, and request schemas on every protected route.
- Configure strict CORS origins in `tower_http::cors::CorsLayer`—never combine wildcard origins with credentials.
- Protect cookie-authenticated state-changing routes from CSRF. Consider `tower_http::csrf::CsrfLayer` (feature `csrf`), which checks `Sec-Fetch-Site` and `Origin`; configure trusted origins narrowly and validate proxy host handling. It permits requests with neither header, so assess clients and add token-based protection if that fallback is unsuitable.
- Rate-limit auth and write endpoints at the reverse proxy or middleware layer.
- Redact secrets, `Authorization` headers, and PII from logs and traces.

## Testing

- **In-memory router tests**: Exercise `axum::Router` directly using `tower::ServiceExt::oneshot` without binding a TCP port.
- **Database tests**: Run migrations and queries against ephemeral databases in CI (test containers or per-test schemas).
- **Negative & hostile input tests**: Verify unauthorized requests, malformed JSON, oversized bodies, and invalid query params return expected 4xx status codes without panicking.
- **OpenAPI drift check**: Generate and verify the `utoipa` OpenAPI document in CI so docs stay in sync with handlers.

## Container Packaging

- Use multi-stage builds with **`cargo-chef`** to cache dependency builds separately from source changes.
- Copy only the compiled binary into a minimal runtime image (`gcr.io/distroless/cc-debian13:nonroot` for glibc builds, `gcr.io/distroless/static-debian13:nonroot` for static musl builds; it includes CA certificates). A bare `scratch` image has no CA store, so outbound HTTPS with rustls platform verification fails unless you copy a CA bundle into the image. A `-slim` Debian image has the same packages and vulnerabilities as the full image.
- Pin base images by **SHA-256 digest** in the `Dockerfile`.
- Run as a **non-root user** with a **read-only root filesystem**.
- Scan images with Trivy and publish a container SBOM and SLSA provenance attestation. Build with `cargo auditable` so the SBOM lists the Rust crates.
- Keep the runtime's default seccomp profile; never use `--privileged`. For multi-arch images, cross-compile on `$BUILDPLATFORM` (cargo-zigbuild or `tonistiigi/xx`) or use native arm64 runners; do not compile under QEMU.
- For systemd deployments, ship a hardened unit (`NoNewPrivileges=`, `ProtectSystem=strict`, `PrivateTmp=`, `CapabilityBoundingSet=`, `SystemCallFilter=@system-service`) and check it in CI with `systemd-analyze security --offline=yes --threshold=30 path/to/my-service.service`. Include an `[Install]` section (`WantedBy=multi-user.target`).
