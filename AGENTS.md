# Agent Guidelines for Rust Tidal Client

This document outlines the development standards and workflows for this project. All AI agents and developers must adhere to these guidelines.

## 1. Build, Test, and Lint Commands

### Basic Workflow
- **Build:** `cargo build`
- **Run:** `cargo run`
- **Check:** `cargo check` (fast compilation check)

### Testing
- **Run all tests:** `cargo test`
- **Run a specific test:** `cargo test test_name_substring`
- **Run tests showing output:** `cargo test -- --nocapture`
- **Run a specific test file:** Not directly supported by Cargo, use filtering: `cargo test --test integration_test_name` or `cargo test module::name`

### Linting & Formatting
- **Format code:** `cargo fmt` (Always run this before committing)
- **Lint code:** `cargo clippy -- -D warnings` (Treat warnings as errors)
- **Fix lints:** `cargo clippy --fix`

## 2. Code Style & Conventions

### General
- **Edition:** Rust 2024 (as specified in `Cargo.toml`).
- **Async Runtime:** `tokio` is the standard async runtime.
- **GUI Framework:** *To be determined* (Likely Iced, Tauri, or Slint - check `Cargo.toml`).

### Naming
- **Variables/Functions:** `snake_case`
- **Types/Structs/Enums:** `UpperCamelCase`
- **Constants:** `SCREAMING_SNAKE_CASE`
- **Files:** `snake_case.rs`

### Imports
- Group imports by crate.
- Order: `std`, external crates, internal modules.
- Avoid wildcard imports (`use foo::*;`) unless absolutely necessary (e.g., preludes).

### Error Handling
- Use `Result<T, E>` for fallible operations.
- Application code: Use `anyhow::Result` for simplicity in `main` and top-level logic.
- Library code: Use `thiserror` to define custom error types if extracting modules into a library.
- **Avoid `.unwrap()`**: Use `.expect("msg")` only if the panic is intentional and impossible to handle. Prefer `?` propagation.

### Comments & Documentation
- **Doc Comments:** Use `///` for public functions and structs.
- **Implementation Comments:** Use `//` for complex logic explanation. Focus on *why*, not *what*.
- **TODOs:** Format as `// TODO: Description`.

### Structuring
- Keep `main.rs` minimal. Move logic to modules in `lib.rs` or separate files in `src/`.
- Use the "New Type" pattern where appropriate to enforce type safety.

## 3. Environment Variables
- Use `.env` files for local development secrets.
- Use the `dotenvy` crate to load them.
- **NEVER** commit `.env` to version control.

## 4. Git & Commits
- Commit messages: Conventional Commits (e.g., `feat: add login`, `fix: crash on start`).
- Keep commits atomic and focused.

## 5. Specific Library Usage
- **Tidal API:** `tidalrs`
- **Audio:** `symphonia` (decoding), `cpal`/`rodio` (playback) - *Check existing deps*.
- **Async:** `tokio`
