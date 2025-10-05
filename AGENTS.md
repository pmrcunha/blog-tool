# Agent Guidelines for blog-tool

## Build/Test Commands
- `cargo build` - Build the project
- `cargo run -- --help` - Run with help to see options
- `cargo test` - Run all tests (currently none in codebase)
- `cargo check` - Fast syntax/type checking
- `cargo clippy` - Linting
- `cargo fmt` - Format code

## Code Style Guidelines
- **Language**: Rust 2024 edition
- **Imports**: Group std imports first, then external crates, then local modules (see main.rs:4-8)
- **Naming**: snake_case for functions/variables, PascalCase for types/enums
- **Error Handling**: Use `Result<T, E>` and `expect()` with descriptive messages
- **Function Signatures**: Use `&String` for owned string parameters, return `Result<String, &str>` for fallible operations
- **Modules**: Separate functionality into modules (html.rs, nostr.rs)
- **CLI**: Use clap with derive macros for argument parsing
- **Dependencies**: Keep minimal - current deps are clap, clio, markdown

## Architecture
- Entry point: main.rs with CLI argument parsing
- Modular design: separate modules for html and nostr generation in src/html/ and src/nostr/
- Module-specific documentation in respective AGENTS.md files
- Simple error propagation with expect() for unrecoverable errors