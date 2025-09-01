# AGENTS.md - Guidelines for AI Agents

## Build Commands
- Build: `cargo build`
- Run: `cargo run`
- Check: `cargo check`

## Test Commands
- Run all tests: `cargo test`
- Run specific test: `cargo test test_name`
- Run tests in module: `cargo test module_name`
- Run with output: `cargo test -- --nocapture`

## Lint Commands
- Lint code: `cargo clippy`
- Fix linting: `cargo clippy --fix`

## Format Commands
- Check code formatting: `cargo fmt --check`
- Fix code formatting: `cargo fmt`

## Code Style
- **Naming**: snake_case for variables/functions/files, CamelCase for types/traits
- **Imports**: Group std lib, external crates, internal modules separately
- **Docs**: Use /// for public API with examples
- **Error Handling**: Use Result<T, E>, avoid unwrap() in production
- **Types**: Explicit types for signatures, inference within functions
- **Format**: 4-space indentation, follow rustfmt
- **Testing**: Write tests in `tests` module in same file as code tested
