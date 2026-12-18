# Architecture

`RustGram-Desktop` is architected around a strict separation between **network/storage I/O** and **GPU UI rendering** so that heavy MTProto syncs, database reads, and media decoding never introduce frame drops on the 120+ FPS GPUI render thread.

---

## Design Principles

1. **Never Block the UI Thread**: The main OS thread is dedicated exclusively to GPUI layout, input handling, and GPU command submission. No synchronous filesystem reads, SQLite queries, or `tokio::Runtime::block_on` calls may happen inside `Render::render` or UI event handlers.
2. **Actor-Driven Core (`rustgram-core`)**: All Telegram state, MTProto sockets, and local persistence live behind an async actor loop running on a dedicated multi-threaded Tokio runtime.
3. **Immutable / Coalesced State Snapshots**: UI views consume lightweight, clone-cheap view models (`Arc` / `SharedString` snapshots) rather than locking shared mutexes across threads.
4. **Explicit Crate Boundaries**: UI components never import `grammers-client` or `tokio` directly; networking and storage primitives never import `gpui`.

---

## Crate Responsibilities

### `crates/rustgram-core`
- **MTProto Networking**: Manages DC connections, authorization keys, update loops, and RPC dispatch via `grammers-client`.
- **Session & Local Cache**: Persists session state and cached dialogs/messages locally without exposing SQL/wire types to the UI.
- **Core Actor (`spawn_core_actor`)**: Accepts `CoreCommand` messages and emits `CoreEvent` updates.

### `crates/rustgram-ui`
- **GPUI Views & Elements**: Implements `gpui::Render` views (chat list, message timeline, composer, auth flow, settings).
- **Theme System**: Centralized `ThemePalette` design tokens supporting instant theme switching with zero allocations on hot paths.
- **Custom Components**: Virtualized lists, custom Telegram message bubbles, avatar badges, and kinetic scroll containers.

### `crates/rustgram-desktop`
- **Process Bootstrap**: Loads `.env` variables, configures `tracing-subscriber`, and initializes the `tokio` multi-threaded runtime on background worker threads (`rustgram-tokio`).
- **OS Integration**: Configures GPUI `Application` and `WindowOptions`, native titlebars/decorations, system tray, and desktop notifications.
- **Bridge Wiring**: Connects `CoreHandle` and the `CoreEvent` stream into GPUI entity invalidation (`cx.notify()`).

---

## Threading & Data Flow Model

```
┌───────────────────────────────────────────┐
│         Main Thread (GPUI Loop)           │
│                                           │
│  User Input / Scroll / Animation Frame    │
│       │                                   │
│       ▼  try_send(CoreCommand)            │
│  ┌──────────┐                             │
│  │CoreHandle│                             │
│  └────┬─────┘                             │
│       │              cx.notify() wakeup   │
│       │                    ▲              │
└───────┼────────────────────┼──────────────┘
        │                    │
   Bounded MPSC        Event / Snapshot
   (backpressure)         Channel
        │                    │
        ▼                    │
┌───────┴────────────────────┼──────────────┐
│   Tokio Worker Pool (rustgram-tokio)      │
│                                           │
│  Core Actor Loop                          │
│   ├── grammers-client (MTProto RPC/Updates)│
│   ├── Local DB / Cache (async I/O)        │
│   └── Media Decoder / Thumbnail Worker    │
└───────────────────────────────────────────┘
```

### Why This Preserves 120+ FPS

- **Non-blocking Dispatch (`try_send`)**: Calling `CoreHandle::send` uses a bounded `tokio::sync::mpsc::Sender::try_send`, returning immediately in nanoseconds even if the background worker is busy syncing thousands of messages.
- **Coalesced UI Wakeups**: Multiple rapid MTProto updates (e.g., burst message batches during initial sync) are aggregated in `rustgram-core` before notifying the GPUI entity, preventing redundant re-renders per frame.
- **Off-Thread Media Pipeline**: Image decoding, sticker rasterization, and waveform extraction occur on background worker threads and upload ready-to-draw RGBA buffers to GPUI textures.

---

## Error & Lifecycle Handling

- **Startup**: Missing `TG_API_ID` / `TG_API_HASH` values degrade gracefully into an unauthenticated onboarding state rather than panicking.
- **Shutdown**: When the GPUI `Application` event loop exits, `rustgram-desktop` dispatches `CoreCommand::Shutdown` so `rustgram-core` flushes pending session/cache writes cleanly before process termination.
