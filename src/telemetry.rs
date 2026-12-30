//! Optional OpenTelemetry tracing (feature `otel`, OFF by default).
//!
//! Default builds compile this module to a no-op: no OpenTelemetry
//! dependency is linked and runtime behaviour is unchanged.
//!
//! With `--features otel`, `init` installs a `tracing` subscriber
//! bridged to an OpenTelemetry SDK tracer provider. Spans are only
//! exported when `OTEL_TRACES_EXPORTER=console` (stdout exporter,
//! for local debugging); otherwise spans are recorded and dropped,
//! so enabling the feature never sends data anywhere by itself.
//! Wiring an OTLP collector exporter is intentionally left to the
//! deployer (endpoint/credentials are deployment policy, not code).
//! `OTEL_SERVICE_NAME` overrides the service name.
//!
//! 預設關閉：未啟用 `otel` feature 時本模組為 no-op，不連結任何
//! OpenTelemetry 相依、行為不變。啟用後僅在
//! `OTEL_TRACES_EXPORTER=console` 時輸出 span 至 stdout，
//! 不會自行把資料送往任何外部端點。

/// Initialise telemetry. No-op unless the `otel` feature is enabled.
#[cfg(not(feature = "otel"))]
pub fn init(_service_name: &str) {}

/// Initialise telemetry (OpenTelemetry + tracing bridge).
#[cfg(feature = "otel")]
pub fn init(service_name: &str) {
    use opentelemetry::trace::TracerProvider as _;
    use opentelemetry_sdk::trace::{SdkTracerProvider, SimpleSpanProcessor};
    use std::sync::OnceLock;
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

    static ONCE: OnceLock<()> = OnceLock::new();
    if ONCE.set(()).is_err() {
        return; // already initialised (e.g. embedded server)
    }
    let name = std::env::var("OTEL_SERVICE_NAME")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| service_name.to_string());
    let resource = opentelemetry_sdk::Resource::builder()
        .with_service_name(name.clone())
        .build();
    let exporter = std::env::var("OTEL_TRACES_EXPORTER")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let builder = SdkTracerProvider::builder().with_resource(resource);
    let provider = if exporter == "console" || exporter == "stdout" {
        builder
            .with_span_processor(SimpleSpanProcessor::new(
                opentelemetry_stdout::SpanExporter::default(),
            ))
            .build()
    } else {
        builder.build()
    };
    let tracer = provider.tracer(name.clone());
    // Keep the provider alive for the process lifetime; dropping it
    // would shut the exporter down. The OS reclaims it at exit.
    std::mem::forget(provider);
    let _ = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(tracer))
        .with(tracing_subscriber::fmt::layer())
        .try_init();
    tracing::info!(service = %name, exporter = %exporter, "telemetry initialised");
}
