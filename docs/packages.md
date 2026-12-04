# Packages

`agent-md` has been structured and configured as a dual library and binary package that can be consumed both as a Rust library dependency and as a CLI binary tool.

The Markdown parser preserves trailing hashes in heading text unless a closing hash sequence is separated by whitespace.
Fenced code blocks retain shorter or differently marked fences as code, and close only with a matching marker of sufficient length.
Fence-like lines with trailing text inside a block remain code and do not close it.
Code fence validation skips YAML frontmatter while retaining original document line numbers.

Configuration discovery returns no parsed configuration for malformed JSON, non-mapping YAML, or a missing explicit configuration path.
An invalid existing file is still reported as present, and an explicitly selected markdownlint file bypasses the automatic discovery exclusion.
Files containing invalid UTF-8 are reported as present but cannot be parsed; an explicit missing path suppresses target-based discovery.
The JSON parser rejects truncated values, invalid collection delimiters, and malformed string escapes.
It also rejects unpaired UTF-16 surrogates and raw control characters in strings.
JSONC comment stripping preserves incomplete strings and lone slashes; an unfinished comment inside an incomplete object leaves invalid JSON.
Date and time constructors validate calendar dates before time and nanosecond values.
Timestamp parsing reports malformed time components, empty fractions, and malformed offsets as parse errors.
YAML parsing reports empty documents, missing mapping separators, inconsistent mapping indentation, and malformed double-quoted escapes.
Section helpers return no result for missing headings and reject top-level insertion into a nonempty file without a final newline.
CLI argument parsing reports missing required values, unknown options, and non-numeric insertion line numbers.
Discovery skips directories named like configuration files, but does not fall back when the selected configuration file is invalid. A markdownlint file cannot enable its own discovery exclusion.

## Changes Made

1. Library Crate Root ([`src/lib.rs`](../src/lib.rs)):
   - Created the root library crate exporting public modules: `commands`, `config`, `config_discovery`, `datetime`, `format`, `ignore`, `json`, `jsonc`, `linter`, `parser`, `rules`, `sections`, `simd`, `types`, and `yaml`.
   - Re-exported core programmatic APIs at crate root for consumers:
     ```rust
     use agent_md::{format_markdown, format_markdown_with_options, parse_markdown, validate_markdown};
     ```

2. CLI Module Extraction ([`src/cli.rs`](../src/cli.rs)) & Main Entry ([`src/main.rs`](../src/main.rs)):
   - Extracted [`Cli`](../src/cli.rs#L8-L27), [`Commands`](../src/cli.rs#L30-L173), and [`get_format_options`](../src/cli.rs#L176-L198) into `cli.rs` so they can be reused programmatically or by tests.
   - Refactored `src/main.rs` to import from `agent_md` as an external consumer of the library.

3. Crate & Packaging Metadata ([`Cargo.toml`](../Cargo.toml)):
   - Configured `[lib]` target (`name = "agent_md"`, `path = "src/lib.rs"`) alongside `[[bin]]`.
   - Added standard crates.io metadata: `description`, `license = "MIT"`, `repository`, `homepage`, `documentation`, `keywords`, and `categories`.
   - Added `exclude` rules to keep the published crate archive compact (reduced from ~4.8 MiB to ~105 KiB).

4. Packaging & Distribution:
   - Build and verify distribution archives with `cargo package --allow-dirty`.

## How Others Can Use It

### As a Rust Library Dependency

Add to `Cargo.toml`:

```toml
[dependencies]
agent-md = "x.y.z" # replace with actual version
```

In Rust code:

```rust
use agent_md::{format_markdown, parse_markdown, validate_markdown};

fn main() {
    let raw = "# Hello\n\n**bold** and <p align=\"center\">\n  <img src=\"badge.png\" />\n</p>";

    // Format according to AI token-saving standards
    let formatted = format_markdown(raw);

    // Validate with AI lint rules
    let lint = validate_markdown(&formatted);
    println!("Valid: {}, errors: {:?}", lint.valid, lint.errors);
}
```

#### As a CLI Tool

```bash
cargo install agent-md
```

Or via Homebrew (macOS and Linux):

```bash
brew tap loclv/tools
brew install agent-md
```

Or packaged via `cargo package --allow-dirty` for local distribution.
