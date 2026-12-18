# RustGram Desktop

[![Rust Version](https://img.shields.io/badge/rust-1.85%2B-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue.svg)](LICENSE)
[![CI](https://github.com/s0nd3r-py/RustGram-Desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/s0nd3r-py/RustGram-Desktop/actions/workflows/ci.yml)

**A blazing-fast, GPU-accelerated Telegram Desktop client written in pure Rust using Zed's GPUI.**

---

## Vision

RustGram Desktop reimagines the desktop messaging experience without Electron bloat, GC pauses, or sluggish DOM layouts. Built from the ground up in pure Rust, it pairs [`gpui`](https://www.gpui.rs/)—Zed's hybrid immediate/retained-mode GPU UI framework—with [`grammers`](https://codeberg.org/Lonami/grammers) for native MTProto networking, delivering silky 120+ FPS scrolling, instant startup, and low memory overhead across Windows, macOS, and Linux.

---

## Workspace Architecture

```
RustGram-Desktop
├── crates/
│   ├── rustgram-core       # Async Tokio runtime, grammers MTProto client, session & SQLite cache
│   ├── rustgram-ui         # GPUI views, Telegram-style components, theme tokens, layout engine
│   └── rustgram-desktop    # Binary entry point, OS windowing, tray/notifications, state binding
├── .github/workflows/ci.yml
├── ARCHITECTURE.md
└── Cargo.toml
```

```mermaid
flowchart LR
    subgraph MainThread["Main Thread (120+ FPS GPUI Loop)"]
        APP["rustgram-desktop\n(Application & Window)"]
        UI["rustgram-ui\n(Views, Bubbles, Themes)"]
        APP --> UI
    end

    subgraph Bridge["Lock-Free / Async Channel Bridge"]
        CMD["CoreCommand\n(Bounded MPSC)"]
        EVT["CoreEvent & State Snapshots\n(Unbounded / Coalesced)"]
    end

    subgraph BackgroundRuntime["Tokio Multi-Thread Runtime"]
        CORE["rustgram-core\n(Actor & Business Logic)"]
        MTPROTO["grammers-client\n(MTProto Transport)"]
        DB["Local Session & Cache\n(SQLite / Media Store)"]
        CORE <--> MTPROTO
        CORE <--> DB
    end

    UI -- "Non-blocking try_send" --> CMD --> CORE
    CORE -- "Notify + Snapshot" --> EVT --> UI
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for a detailed breakdown of thread boundaries, backpressure, and frame-pacing guarantees.

---

## Feature Roadmap

| Area | Status | Planned Capabilities |
| :--- | :--- | :--- |
| **Workspace & CI** | ✅ Done | Multi-crate Cargo workspace, cross-platform GitHub Actions CI, toolchain pinning |
| **Auth** | 🚧 Planned | Phone number & QR code login, 2FA SRP password verification, multi-account sessions |
| **Chats** | 🚧 Planned | Virtualized chat list & folders, unread counters, typing indicators, pin/archive, search |
| **Media** | 🚧 Planned | Progressive image/video decoding off the UI thread, sticker/TGS rendering, voice notes |
| **Custom Bubbles** | 🚧 Planned | Tailored outgoing/incoming message bubbles, reply previews, reactions, markdown formatting |
| **Themes** | 🚧 Planned | Live hot-swappable palettes (Telegram Dark, Classic Light, OLED Black, custom `.tdesktop-theme`) |

---

## Prerequisites & Build Instructions

### 1. Common Requirements

- **Rust** (`stable` channel, 1.85+): installed via [rustup](https://rustup.rs/) (`rust-toolchain.toml` automatically provisions `rustfmt` and `clippy`).
- **Telegram API Credentials**: register an application at [my.telegram.org/apps](https://my.telegram.org/apps), then copy `.env.example` to `.env`:

```bash
cp .env.example .env
# Edit .env with your TG_API_ID and TG_API_HASH
```

### 2. Platform-Specific Dependencies

#### Windows (MSVC)
- Install **Visual Studio Build Tools** with the *Desktop development with C++* workload and the **Windows 10/11 SDK**.
- Ensure Vulkan or DirectX 12 drivers are up to date.

```powershell
cargo run --package rustgram-desktop
```

#### macOS
- Install Xcode Command Line Tools (`xcode-select --install`).
- GPUI renders natively via **Metal**.

```bash
cargo run --package rustgram-desktop
```

#### Linux (Ubuntu / Debian)
Install the system headers required for GPUI's Wayland/X11 windowing, font discovery, and Vulkan rendering:

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential \
  pkg-config \
  libfontconfig1-dev \
  libwayland-dev \
  libxkbcommon-dev \
  libxkbcommon-x11-dev \
  libxcb1-dev \
  libxcb-render0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  libvulkan1 \
  libvulkan-dev \
  libssl-dev
```

Then build and run:

```bash
cargo run --package rustgram-desktop
```

---

## Development & Verification

```bash
# Check formatting
cargo fmt --all -- --check

# Run strict Clippy lints across all targets
cargo clippy --workspace --all-targets -- -D warnings

# Run workspace tests
cargo test --workspace
```

---

## Contributing

Contributions are warmly welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request.

## License

RustGram Desktop is dual-licensed under either **MIT** or **Apache-2.0**, at your option. See [LICENSE](LICENSE) for full terms.
