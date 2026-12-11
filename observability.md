# OpenTelemetry for Rust Services

Use traces to follow requests, metrics to track rates and distributions, and
logs to record events that help explain failures. Agree on the service name,
environment, and version fields before deploying. Keep the resource attributes
consistent across all three signals.

## Instrument request boundaries

- Extract the incoming W3C trace context and use it as the parent of the server
  span. Inject context into outbound requests. Test propagation between two
  services and across spawned tasks. Apply your trust policy to incoming
  context and baggage.
- Name spans by operation or route template. Record status and duration at
  the service boundary. Add spans for significant dependencies and operations.
- Use bounded metric dimensions such as route template, method, and status
  class. Keep raw URLs, user IDs, tokens, and request bodies out of metric
  labels and review span and log fields for sensitive data.
- Set a trace sampling policy and record it with the measurement. Use metrics
  for request counts and latency distributions even when traces are sampled.

## Operate the export path

Set exporter deadlines and bounded queues. Exercise endpoint failure and
inspect SDK or collector diagnostics for timeouts and dropped records. Keep
local service health visible during an exporter outage. When shutting down,
stop accepting work, drain requests, and give the providers a bounded time to
flush. Log export failures through a path that does not rely on the failing
exporter.

Run representative load against the same release build with export disabled
and enabled. Hold the concurrency, warm-up, backend, and duration fixed. Record
the sampling settings, request latency, throughput, CPU, memory, and export
failures. Test a slow or unavailable collector separately. Use
[the Rust and OpenObserve example](https://github.com/kerryhatcher/rusty-dev/tree/main/examples/rust-openobserve) to
exercise the three signal paths.

[OpenTelemetry Rust SDK](https://opentelemetry.io/docs/languages/rust/) ·
[OpenTelemetry context propagation](https://opentelemetry.io/docs/concepts/context-propagation/) ·
[OpenObserve OTLP setup](https://openobserve.ai/opentelemetry/rust/)

## Diagnose deadlocks separately

When requests stop making progress and traces show where requests stall,
inspect lock ownership and waits. The Deloxide paper evaluates runtime
deadlock detection under stress testing. Its results describe that workload
and diagnostic technique.
[Deloxide](https://doi.org/10.1016/j.infsof.2026.108343)
