use axum::{Router, extract::State, routing::get};
use opentelemetry::{
    KeyValue,
    metrics::{Counter, MeterProvider},
    trace::TracerProvider,
};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{
    Resource, logs::SdkLoggerProvider, metrics::SdkMeterProvider, trace::SdkTracerProvider,
};
use tracing_subscriber::{Layer, filter::filter_fn, prelude::*};

async fn hello(State(requests): State<Option<Counter<u64>>>) -> &'static str {
    if let Some(requests) = requests {
        requests.add(1, &[KeyValue::new("http.route", "/")]);
    }
    tracing::info!(target: "rust_openobserve_example", "Handled request");
    "hello\n"
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    let providers = if std::env::args_os().any(|arg| arg == "--no-otlp") {
        None
    } else {
        let resource = Resource::builder()
            .with_service_name("rust-openobserve-example")
            .build();
        let span_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .build()?;
        let metric_exporter = opentelemetry_otlp::MetricExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .build()?;
        let log_exporter = opentelemetry_otlp::LogExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .build()?;
        let traces = SdkTracerProvider::builder()
            .with_batch_exporter(span_exporter)
            .with_resource(resource.clone())
            .build();
        let metrics = SdkMeterProvider::builder()
            .with_periodic_exporter(metric_exporter)
            .with_resource(resource.clone())
            .build();
        let logs = SdkLoggerProvider::builder()
            .with_batch_exporter(log_exporter)
            .with_resource(resource)
            .build();
        let trace_layer = tracing_opentelemetry::layer()
            .with_tracer(traces.tracer("rust-openobserve-example"))
            .with_filter(filter_fn(|meta| {
                meta.target() == "rust_openobserve_example"
            }));
        let log_layer = OpenTelemetryTracingBridge::new(&logs).with_filter(filter_fn(|meta| {
            meta.target() == "rust_openobserve_example"
        }));
        tracing_subscriber::registry()
            .with(trace_layer)
            .with(log_layer)
            .try_init()?;
        Some((traces, metrics, logs))
    };
    let requests = providers.as_ref().map(|(_, metrics, _)| {
        metrics
            .meter("rust-openobserve-example")
            .u64_counter("example.http.requests")
            .build()
    });
    let app = Router::new()
        .route("/", get(hello))
        .with_state(requests)
        .layer(axum::middleware::from_fn(
            |request: axum::extract::Request, next: axum::middleware::Next| {
                use tracing::Instrument;
                next.run(request).instrument(tracing::info_span!(
                    target: "rust_openobserve_example",
                    "GET /",
                    "http.route" = "/"
                ))
            },
        ));
    let result = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            if let Err(error) = tokio::signal::ctrl_c().await {
                eprintln!("Could not install Ctrl-C handler: {error}");
            }
        })
        .await;
    if let Some((traces, metrics, logs)) = providers {
        let results = tokio::task::spawn_blocking(move || {
            [traces.shutdown(), metrics.shutdown(), logs.shutdown()]
        })
        .await?;
        for error in results.into_iter().filter_map(Result::err) {
            eprintln!("Telemetry shutdown failed: {error}");
        }
    }
    result?;
    Ok(())
}
