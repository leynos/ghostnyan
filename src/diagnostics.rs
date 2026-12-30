//! Collect application diagnostics once at the campaign or viewer entrypoint.

use tracing_subscriber::{
    Layer,
    filter::filter_fn,
    fmt::MakeWriter,
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

/// Build the same filtered subscriber for process startup and local tests.
///
/// For example, an audio event with target `ghostnyan::audio` reaches `writer`,
/// while a dependency event with target `rodio` does not.
pub(crate) fn subscriber<W>(writer: W) -> impl tracing::Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::registry().with(
        tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(writer)
            .with_filter(filter_fn(|metadata| {
                metadata.target().starts_with("ghostnyan")
            })),
    )
}

pub(crate) fn init() {
    // An embedding host may already own the process subscriber.
    let _installed = subscriber(std::io::stderr).try_init();
}
