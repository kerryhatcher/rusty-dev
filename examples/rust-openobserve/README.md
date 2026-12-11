# Send Rust telemetry to OpenObserve

This local service sends an HTTP request span, a request counter, and a log
record using OTLP/HTTP with protobuf. It listens on `127.0.0.1:3000`. The
example creates local traces. See the [production guide](../../observability.md)
for cross-service propagation and operating guidance.

1. Use a running OpenObserve instance. Set the OTLP HTTP endpoint to the
   organization URL and obtain an authorization header from the OpenObserve
   ingestion configuration.
2. Supply the endpoint and header in the process environment. Use HTTPS for
   a remote backend. Source the real credential from your secret store.

   ```bash
   export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:5080/api/default
   export OTEL_EXPORTER_OTLP_HEADERS='Authorization=Basic%20REPLACE_WITH_TOKEN'
   cargo build --release --locked
   ./target/release/rust-openobserve-example
   ```

3. Run `curl --fail http://127.0.0.1:3000/` from another terminal. Stop the
   service with Ctrl-C to flush the pipelines. In OpenObserve, look for the
   service `rust-openobserve-example`, the `GET /` span, the
   `example.http.requests` instrument, and a `Handled request` log record.
   The metrics backend can normalize the instrument name when storing it.

For a comparison run, start the same binary with `--no-otlp` and repeat the
same request load. Record the endpoint, sampling policy, and load parameters
alongside CPU, memory, throughput, and response latency.

[OpenObserve Rust and OTLP setup](https://openobserve.ai/opentelemetry/rust/) ·
[OpenTelemetry Rust SDK](https://opentelemetry.io/docs/languages/rust/)
