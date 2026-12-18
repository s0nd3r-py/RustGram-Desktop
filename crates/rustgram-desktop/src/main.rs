//! Binary entry point for `RustGram-Desktop`.
//!
//! Bootstraps structured logging, loads `.env` configuration, launches the
//! background Tokio MTProto runtime, and starts the GPUI desktop event loop on
//! the main thread.

use gpui::{AppContext, Application, Bounds, WindowBounds, WindowOptions, px, size};
use rustgram_core::{CoreCommand, CoreConfig, spawn_core_actor};
use rustgram_ui::RootView;
use tracing_subscriber::EnvFilter;

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    init_tracing();

    let config = match CoreConfig::from_env() {
        Ok(cfg) => Some(cfg),
        Err(err) => {
            tracing::warn!("Running without active Telegram credentials: {err}");
            None
        }
    };

    // Keep the Tokio multi-threaded runtime on dedicated worker threads so the
    // main thread remains completely free for GPUI's 120+ FPS render loop.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("rustgram-tokio")
        .build()?;

    let (core_handle, mut core_events) = runtime.block_on(async { spawn_core_actor(config) });

    runtime.spawn(async move {
        while let Some(event) = core_events.recv().await {
            tracing::debug!(?event, "Received core event");
        }
    });

    let ui_core_handle = core_handle.clone();
    Application::new().run(move |cx| {
        let bounds = Bounds::centered(None, size(px(1100.0), px(740.0)), cx);
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        if let Err(err) = cx.open_window(window_options, |_window, cx| {
            cx.new(|_| RootView::new(Some(ui_core_handle.clone())))
        }) {
            tracing::error!("Failed to open main window: {err}");
        }
    });

    let _ = core_handle.send(CoreCommand::Shutdown);
    Ok(())
}
