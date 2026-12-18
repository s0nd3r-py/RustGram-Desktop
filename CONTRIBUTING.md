# Contributing to RustGram Desktop

Thank you for your interest in contributing to **RustGram Desktop**! We appreciate bug reports, documentation improvements, UI polish, and feature pull requests.

---

## Getting Started

1. **Fork & Clone** the repository:
   ```bash
   git clone https://github.com/s0nd3r-py/RustGram-Desktop.git
   cd RustGram-Desktop
   ```
2. **Install Rust**: Ensure you have [rustup](https://rustup.rs/) installed. `rust-toolchain.toml` will automatically select the required `stable` channel along with `rustfmt` and `clippy`.
3. **Install Platform Dependencies**: Follow the OS-specific instructions in [README.md](README.md#prerequisites--build-instructions).
4. **Configure Environment**:
   ```bash
   cp .env.example .env
   ```
   Populate `TG_API_ID` and `TG_API_HASH` from [my.telegram.org/apps](https://my.telegram.org/apps) if testing live MTProto flows.

---

## Workspace Structure

- `crates/rustgram-core`: Async Tokio runtime, `grammers` MTProto logic, session storage, and caching. Must remain free of `gpui` dependencies.
- `crates/rustgram-ui`: GPUI views, components, and themes. Must never perform blocking I/O on the render thread.
- `crates/rustgram-desktop`: Desktop binary, OS windowing, and Core↔UI wiring.

---

## Code Style & Quality Checks

Before pushing or opening a pull request, run the full local verification suite:

```bash
# Format all crates
cargo fmt --all

# Check formatting without modifying files (enforced in CI)
cargo fmt --all -- --check

# Run Clippy with warnings treated as errors (enforced in CI)
cargo clippy --workspace --all-targets -- -D warnings

# Run all workspace tests
cargo test --workspace
```

### Engineering Guidelines

- **Keep UI frames lock-free**: Never call blocking I/O, `std::thread::sleep`, or `.block_on()` on the GPUI main thread.
- **Minimize allocations in `render()`**: Prefer `SharedString`, `Arc`, and precomputed style/theme tokens.
- **Document public APIs**: Add concise `///` doc comments for new public structs, enums, traits, and functions.
- **Test core logic**: Add unit tests in `rustgram-core` for state transitions, parsers, and error paths.

---

## Commit Message Convention

This repository follows **[Conventional Commits](https://www.conventionalcommits.org/)**:

```text
<type>(<optional scope>): <short imperative summary>
```

Common types:
- `feat`: A new user-facing feature (e.g. `feat(ui): add virtualized chat list`)
- `fix`: A bug fix (e.g. `fix(core): handle DC migration reconnect`)
- `perf`: Performance or frame-time improvement
- `refactor`: Code restructuring with no behavior change
- `docs`: Documentation updates (`README.md`, `ARCHITECTURE.md`, docstrings)
- `test`: Adding or updating tests
- `ci`: GitHub Actions or build script changes
- `chore`: Maintenance, dependency bumps, or workspace scaffolding

---

## Pull Request Process

1. Create a descriptive branch (`feat/chat-sidebar`, `fix/window-dpi-scaling`).
2. Ensure all CI checks (`fmt`, `check`, `clippy`, `test`) pass across platforms.
3. Keep PRs focused and well-scoped; explain *why* the change is needed in the PR description.
4. By submitting a contribution, you agree that it will be dual-licensed under the terms in [LICENSE](LICENSE) (MIT / Apache-2.0).
