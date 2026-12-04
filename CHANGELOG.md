# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Fixed

- Ignore code fence markers in YAML frontmatter when checking for unclosed blocks.
- Preserve fence-like code lines with trailing text until a valid closing fence.
- Parse tilde fences and preserve shorter or differently marked fences inside code blocks.
- Preserve trailing hashes in heading text when they are not separated by whitespace.

### Tests

- Cover empty YAML documents, malformed mappings, inconsistent indentation, and invalid quoted escapes.
- Cover missing sections, section boundaries, and insertion without a final newline.
- Cover missing CLI arguments, unknown options, and invalid insertion line numbers.
- Cover unpaired JSON surrogate escapes, raw control characters, and incomplete escapes.

### Tests

- Cover malformed configuration, non-mapping YAML, and missing explicit configuration paths.
- Cover invalid configuration status, explicit markdownlint files, and non-boolean ignore settings.
- Cover invalid UTF-8, missing explicit overrides, and the ignore flag with a missing configuration.
- Cover truncated JSON values, invalid delimiters, and malformed string escapes.
- Cover invalid configuration priority, directories named as configuration files, and foreign discovery settings.
- Cover incomplete JSONC strings and comments, and lone slashes outside comments.
- Cover date and time validation boundaries, error precedence, and malformed date components.
- Cover timestamp parsing errors for malformed time components, empty fractions, and offsets.

## [0.5.3] - 2026-11-10

### Fixed

- Configuration Discovery for Stdin Formatting: Updated `find_config_for_target_raw` to search ancestor directories when `target_path` is omitted (e.g. `agent-md fmt --stdin`), ensuring workspace `agent-md.json` files are discovered even when invoked without a direct file argument.
- VS Code Extension CWD Parameter: Updated VS Code formatter to pass `--cwd` and process `cwd` pointing to the active document directory, enabling editor auto-formatting to properly locate and respect workspace configuration.

### Tests

- Comprehensive Unit Test Coverage for All Options: Added exhaustive unit tests covering all 19 configuration options in `ResolvedConfig` (individually verifying kebab-case, snake_case, nested `format` object, and precedence rules), all 10 formatting options in `FormatOptions` (verifying individual enabled and disabled formatting effects), and CLI flag overrides and fallbacks in `get_format_options_for_target_with_options`.

## [0.5.2] - 2026-11-05

### Fixed

- Configuration Key Aliases: Supported snake_case keys (such as `blanks_around_headings`, `blanks_around_lists`, `blanks_around_fences`, `blanks_around_tables`, `first_line_heading`, `line_length`, `max_line_length`, etc.) in configuration files (`agent-md.json`, `.agent-md.json`), allowing options like `"blanks_around_lists": false` and `"blanks_around_headings": false` to properly resolve and take effect during formatting and linting. Also supported specifying spacing options within `format` objects.

## [0.5.1] - 2026-11-01

### Added

- KaTeX and LaTeX Math Formatting Preservation: Ensured KaTeX and LaTeX math expressions are preserved completely untouched by the formatter and cleanly supported by the linter. Added `find_math_span_end` to detect inline (`$...$`) and single-line display (`$$...$$`) math spans, preventing `remove_bold_markers`, `remove_emphasis_markers`, `collapse_multiple_spaces`, `minify_html_tags_in_text`, and table cell formatting from stripping subscripts (`_`), multiplication or asterisks (`*`), powers (`**`), spacing, comparison operators (`<`, `>`), or table pipes (`|`). Added `MarkdownBlock::MathBlock` to natively parse and preserve multi-line `$$...$$` display math blocks. Exempted math spans from `no-ascii-graph` and `no-bold` linter rules to eliminate false-positive warnings on mathematical notations and integrals. Added comprehensive unit test coverage for KaTeX expressions across inline equations, display blocks, lists, blockquotes, tables, and nested markdown code blocks.
- Homebrew Tap (`loclv/homebrew-tools`): Published build-from-source `agent-md` formula installable via `brew tap loclv/tools` followed by `brew install agent-md`. The formula compiles the `v0.5.1` GitHub release tarball locally with `cargo`.

## [0.5.0] - 2026-10-01

### Added

- Per-file `overrides` in `agent-md.json`: Added `overrides` array with `includes` globs, optional `excludes`, and a `rules` object using the same keys as top-level config (for example `blanks-around-lists`). Matching entries apply in order per target file, so `scripts/*` and `docs/*` can disable blank lines around lists while other paths keep defaults. `lint` resolves overrides per file and `fmt` re-resolves per file for directory runs.

- Native DateTime Module (`src/datetime.rs`): Added zero-dependency date and time utility functions and structures (`Date`, `DateTime`, `Weekday`, `DateTimeError`). Features UTC timestamp generation (`now_iso8601`, `today_iso8601`), civil calendar conversions with Howard Hinnant algorithm, leap year calculations, ISO 8601 / RFC 3339 parsing with timezone offset normalization, Unix epoch seconds and milliseconds conversions, and comprehensive strftime-style formatting (`%Y`, `%m`, `%d`, `%H`, `%M`, `%S`, `%f`, etc.).

### Removed

- Removed `chrono` Dependency: Completely eliminated `chrono = "0.4"` and all transitive dependencies (`iana-time-zone`, `js-sys`, `log`, `futures-util`, `pin-project-lite`, `slab`, `wasm-bindgen`, `windows-core`, `windows-implement`, `windows-interface`, `windows-result`, `windows-strings`), saving 238 lines from `Cargo.lock` and removing external OS-level bindings.

### Documentation

- Refactored `README.md` and `README-vi.md`: Cleaned up the landing pages by extracting verbose documentation into dedicated guides in `docs/`, organizing a central Documentation index, and keeping READMEs focused and concise.
- Dedicated VS Code Extension Guide (`docs/vscode-extension.md`): Extracted full extension installation, settings, and keybinding documentation into a standalone reference guide.
- Enriched LLM Agent Guidelines (`docs/llm-agent-rule.md`): Expanded agent rules with section reading/writing, configuration discovery with `--cwd`, and integration workflows.
- Extracted Vietnamese CLI Usage Guide (`docs/cli-usage-guide-vi.md`): Moved exhaustive CLI commands, formatting options, and parsing rules to the docs folder.

## [0.4.0] - 2026-10-01

### Fixed

- Table Formatting Escaped Pipes: Fixed an issue where escaped pipes (`\|`) representing literal characters or "or" conditions inside table cells were erroneously split into multiple cells and formatted with extra spaces (e.g. `cell \ | cell`). Table cell splitting now treats escaped pipes (`\|`) and pipes inside inline code spans as cell content rather than column delimiters.
- Table Column Count and Trailing Space Validation: Updated table syntax and trailing space linters in `simple_tables` to ignore escaped pipes (`\|`) when computing table column limits and checking cell whitespace.
- Backslash Escape Handling: Reviewed and improved backslash escape logic across `find_link_destination_end`, `find_code_span_end`, `find_useless_link`, `remove_bold_markers`, `remove_emphasis_markers`, and `strip_bold_from_cell`, ensuring even counts of backslashes (escaped backslashes `\\`) do not falsely escape following delimiters.

### Added

- Native JSON Module (`src/json.rs`): Zero-dependency JSON parser, serializer, and dynamic value model (`JsonValue`, `JsonObject`). Features recursive descent parsing, compact and pretty (2-space) formatting, full UTF-8 escape handling, and a `ToJson` trait implemented for all CLI response structures.
- Native YAML Parser (`src/yaml.rs`): Zero-dependency indentation-based YAML mapping and list parser for `.markdownlint.yaml` and `.markdownlint.yml` configuration files.

### Removed

- Removed `serde`, `serde_json`, and `serde_yaml` Dependencies: Replaced external serialization and configuration crates with internal zero-dependency modules `src/json.rs` and `src/yaml.rs`. Pruned transitive dependencies including `syn`, `quote`, `proc-macro2`, `serde_derive`, `unsafe-libyaml`, `itoa`, `ryu`, `indexmap`, `hashbrown`, and `equivalent`, substantially reducing compilation time and removing all unsafe transpiled C code.
- Removed `pulldown-cmark` Dependency: Replaced external `pulldown-cmark` parser usage in `src/commands.rs` (`parse_markdown` and `parse_markdown_to_jsonl`) with the internal native block parser in `src/parser.rs`. Heading blocks now track 1-based line numbers directly, and JSONL extraction processes internal blocks (`heading`, `code_block`, `paragraph`, `list`, `table`). This eliminates `pulldown-cmark` and its transitive dependencies (`pulldown-cmark-escape`, `unicase`, `getopts`, `unicode-width`), making agent-md lighter and reducing compilation overhead.

## [0.3.0] - 2026-09-30

### Added

- SIMD Optimization Module: Added `src/simd.rs` providing cross-platform SIMD vectorization primitives (ARM NEON and x86_64 AVX2/SSE2 with runtime feature detection and scalar fallbacks) for newline counting (`count_newlines`), two-byte set membership (`has_byte2`), consecutive space detection (`has_consecutive_spaces`), and case-insensitive ASCII substring search (`contains_ascii_case_insensitive`).
- SIMD Accelerated Linter and Formatter: Integrated SIMD acceleration into `cmd_search`, heading line numbering in `commands.rs`, bold and emphasis marker stripping in `format/lines.rs`, space collapsing in `format/lines.rs`, bold linting in `rules/no_bold.rs`, graph indicator searches in `rules/no_ascii_graph.rs`, table syntax checks in `rules/simple_tables.rs`, and link checks in `rules/useless_links.rs`.

### Fixed

- Folder Tree Indentation: Fixed an issue in `format_folder_structure` where nested branches under folders retained 4-space indentation instead of normalizing to 2 spaces. Nested leading space indentation is now scaled from 4 spaces to 2 spaces while preserving idempotency and existing 2-space indented structures.

## [0.2.17] - 2026-09-28

### Added

- Global `--cwd` Option: Added global `--cwd <path>` option to specify a working directory for configuration discovery. This allows reading configuration files from a different directory than the current working directory. The option works with all commands and integrates with the existing configuration discovery system.
- Configuration Discovery Enhancement: Updated `lint`, `lint-file`, `fmt`, and `config` commands to use the `--cwd` option for configuration file discovery, providing more flexibility in multi-project workflows.
- CWD Option Tests: Added unit tests for CLI parsing of the global `--cwd` flag, including validation with different commands (fmt, config) and proper argument handling.

### Fixed

- Lint CWD Target Resolution: Fixed an issue in `cmd_lint_with_options` where `--cwd` was ignored when linting a file path instead of raw content.
- Config Precedence: Fixed option precedence in `cmd_config_with_options` so explicit `--config` or path arguments take precedence over the `--cwd` directory fallback.

### VS Code Extension

- Formatter test suite: Added unit and integration tests covering all format settings (`agentMd.format.removeBold`, `agentMd.format.compactBlankLines`, `agentMd.format.collapseSpaces`, `agentMd.format.removeHorizontalRules`, `agentMd.format.removeEmphasis`).
- Formatter module: Extracted argument builder and execution helper into modular `formatter.ts` with `cwd` awareness.

## [0.2.16] - 2026-09-27

### Fixed

- HTML Block Single-Line Collapse: `format_html_block` now collapses each HTML block onto a single line, joining tag boundaries directly and text lines with a single space, so multiline blocks such as centered `div` headers format to one line. Blocks containing `pre`, `code`, `textarea`, `script`, or `style` keep line breaks to preserve significant whitespace. Setting `minify-html` (or `minify_html`) to `false` in `agent-md.json`, or passing `--minify-html=false`, leaves HTML blocks unchanged.

### Added

- Ignore Markdownlint Config Option: Added global `--ignore-markdownlintrc` flag (default `false`) to skip `markdownlintrc.*` configuration files during discovery for `lint`, `lint-file`, `fmt`, and `config` commands.
- Markdownlintrc Variants Support: Extended configuration discovery to `markdownlintrc.*` fallbacks (`.markdownlint.json`, `.markdownlint.jsonc`, `.markdownlint.yaml`, `.markdownlint.yml`, `.markdownlintrc`, `.markdownlintrc.json`) with JSON, JSONC, and YAML parsing.
- Config API With Options: Added `*_with_options` variants (`find_config_file_with_options`, `find_config_for_target_with_options`, `get_config_with_options`, `get_config_status_with_options`, `validate_markdown_for_target_with_options`, `get_format_options_with_options`) preserving existing defaults (not ignored).
- Config File Key: Added `ignore-markdownlintrc` (or `ignore_markdownlintrc`) key for `agent-md.json`, parsed into `ResolvedConfig` and honored during discovery via `get_effective_ignore_markdownlintrc` and `config_value_ignores_markdownlintrc`. The CLI flag always wins, and only native `agent-md.json` files are consulted for this key. Also added to the default config template.

### Tests

- Markdownlintrc Ignore Tests: Added unit tests for candidate filtering, native-file preference, explicit-file override, YAML and JSONC parsing, and strict JSON behavior.
- Config File Key Tests: Added unit tests for kebab-case and snake_case key parsing, native-key ignoring, `markdownlintrc.*` keys never applying, and ancestor native keys skipping subdirectory `markdownlintrc.*` files.
- Scanner Edge Cases: Added unit tests for URLs in strings, escaped quotes and backslashes, line-number preservation across block comments, unterminated comments, and multibyte content.

### Refactored

- SIMD Comment Stripping: Rewrote `strip_json_comments` in `src/config.rs` around `memchr` SIMD scanning with bulk text copies (added `memchr` dependency), keeping byte-exact behavior including newline preservation and escaped-quote handling.
- Config Discovery Helpers: Extracted shared `get_bool_alias` key lookup, unified `parse_config_str` branches behind `parse_yaml_object`, and extracted `ancestor_start_dir` for target-based discovery.
- Test Isolation: Added RAII `TestDir` guard in `src/config.rs` tests, removing manual temp-directory setup and teardown from every test.
- JSONC Module: Moved `strip_json_comments` from `src/config.rs` into the new `src/jsonc.rs` module with its edge-case tests, leaving a `pub(crate)` import for the config layer.

## [0.2.15] - 2026-09-25

### Fixed

- Pure URL and Schemeless Autolink Preservation: Fixed an issue where pure URLs and schemeless autolinks in angle brackets such as `<example.dev/getting-started/installation/>` were misclassified as HTML tags during formatting and corrupted into fake HTML attributes like `<example.dev getting-started installation />`. Added `is_pure_url_autolink` helper and hardened tag parsing to reject non-HTML structures and unquoted slashes.

### Tests

- Pure URL Autolink Preservation Tests: Added unit tests ensuring pure URLs with domains, paths, and trailing slashes are preserved unchanged during formatting.

## [0.2.14] - 2026-09-21

### Fixed

- Format Options in Config Files: Fixed an issue where format configuration options such as `remove_bold` in `agent-md.json` or `.agent-md.json` were ignored by the formatter because `ResolvedConfig` did not parse them and `get_format_options` defaulted to CLI flags.
- Bold Preservation when Emphasis Removal is Active: Fixed an issue where `remove_emphasis_markers` stripped asterisks from `**bold**` and `__bold__` markers when `remove_bold` was set to false, turning bold text into italic text.

### Added

- Formatter Configuration Support: Added support for `remove_bold` / `remove-bold`, `compact_blank_lines`, `collapse_spaces`, `remove_horizontal_rules`, `remove_emphasis`, and `minify_html` in `agent-md.json`, `.agent-md.json`, and `.markdownlint.json`, with support for kebab-case, snake_case, and nested `format` objects.
- CLI Option Overrides: Formatter CLI arguments now use optional values with equals syntax (`--remove-bold=false`), allowing configuration files to provide default values while CLI arguments can explicitly override them.
- Ancestor Directory Configuration Discovery: Added automatic configuration discovery for `fmt`, `lint`, and `config` commands that searches starting in the target Markdown file's directory and walks up parent directories to locate `.agent-md.json`, `agent-md.json`, or `.markdownlint.json`, falling back to the current working directory unless `--config` is explicitly specified.

### Tests

- Format Configuration Tests: Added unit tests verifying format option parsing, aliases (kebab-case, snake_case, nested `format` objects), template validation, and CLI option overrides.
- Ancestor Discovery Tests: Added unit tests verifying ancestor directory traversal, closest configuration discovery, and explicit configuration overrides.
- Bold Preservation Tests: Added unit tests ensuring bold markers (`**` and `__`) are preserved when bold removal is disabled even if emphasis removal is enabled.

## [0.2.13] - 2026-09-17

### Added

- Ignore File Support: Added support for `.markdownlintignore` at the current folder, merging ignore patterns with the current Git ignore list (`.gitignore`) and deduplicating identical entries.
- Ignore CLI Command: Added `agent-md ignore [path]` subcommand to inspect merged and deduplicated ignore patterns as JSON (or pretty-printed with `--human`).
- Ignore Module: Added `src/ignore.rs` with `read_ignore_file`, `get_markdownlint_ignore`, `get_git_ignore`, `get_ignore_list`, `merge_ignore_lists`, and `is_ignored` pattern matching supporting directories, rooted paths, and wildcards.
- List and Format Filtering: Integrated ignore matching into `agent-md list` and `collect_markdown_files` (`agent-md fmt <dir>`) to skip ignored files and folders automatically.
- HTML Minification in Formatter: Added `minify_html` formatter logic to strip useless spaces, tabs, and newlines inside HTML tags and elements while strictly preserving original HTML tag names, attribute names, and quoted attribute values.
- HTML Block Parsing: Added `MarkdownBlock::Html` variant to the structured parser to detect and group multiline HTML blocks and comments.
- HTML Tag Minification: Created `src/format/html.rs` with `minify_html_tag`, `minify_html_tags_in_text`, `format_html_block`, and helper functions to normalize multiline tags and merge standalone closing tags into preceding element lines.
- CLI Option: Added `--minify-html` flag (default `true`) to `agent-md fmt` command and integrated into `FormatOptions`.
- Library Crate Support: Converted `agent-md` into both a library crate and a binary crate with `src/lib.rs` and `[lib]` target configuration in `Cargo.toml`.
- Programmatic APIs: Re-exported core APIs (`format_markdown`, `validate_markdown`, `parse_markdown`, `FormatOptions`, etc.) from root module for other Rust crates to consume.
- Crate Packaging Metadata: Added description, repository, homepage, documentation, keywords, categories, and exclude list to `Cargo.toml`, plus root `LICENSE` file for publishing to crates.io.
- Makefile Package Targets: Added `make package` and `make bundle` targets for building distribution packages.
- Documentation: Updated `README.md`, `README-vi.md`, and `docs/markdown-writing-rules.md` with HTML minification behavior and Rust library usage examples.

### Fixed

- Markdown Autolink Preservation: Fixed an issue where Markdown autolinks like `<https://mise.en.dev/getting-started.html>` and `<user@example.com>` were misclassified as HTML tags during formatting, incorrectly truncating them into `<https: />`. Added `is_autolink`, `is_uri_autolink`, and `is_email_autolink` helpers to ensure CommonMark URI and email autolinks are preserved untouched.
- URL and Link Destination Preservation: Fixed an issue where URLs containing underscores or asterisks in inline link destinations, reference link definitions, autolinks, or HTML attributes were corrupted by bold and emphasis stripping (e.g. `__init__.py` becoming `init.py`). Added protected link destination skipping to `remove_bold_markers`, `remove_emphasis_markers`, and `strip_bold_from_cell`.
- Linter False Positive Exemptions for URLs: Updated `find_bold_text` and `validate_table_syntax` to exempt link destinations, autolinks, and HTML tags from `no-bold` errors and table inline formatting warnings.

### Tests

- Ignore Support Tests: Added unit and integration tests verifying `.markdownlintignore` reading, `.gitignore` parsing, list merging, deduplication, directory matching, rooted pattern matching, wildcards, negation patterns, and directory-level file collection skipping.
- HTML Minification Tests: Added unit test suite in `src/format/tests.rs` covering single tags, multiline tags, nested HTML tags, attribute values with spaces, multiple children, comments, code block preservation, and option toggles.
- Autolink Preservation Tests: Added unit tests verifying that URI and email autolinks within paragraphs, inline code, and text blocks remain unchanged during formatting.
- URL and Link Destination Tests: Added unit tests in `src/format/tests.rs`, `src/rules/no_bold.rs`, and `src/rules/simple_tables.rs` verifying that URLs with underscores, reference links, and HTML attributes are preserved without lint errors or formatting corruption.

## [0.2.12] - 2026-09-13

### Added

- VS Code Extension Fallback Resolution: Added automatic binary detection in `vscode-extension` to discover `agent-md` in workspace `target/release`, `target/debug`, `~/.cargo/bin`, `~/.local/bin`, and standard user paths when not present in IDE process `PATH`.
- VS Code Extension Tilde Expansion: Added support for `~` and `~/` expansion in `agentMd.path` settings.
- VS Code Extension Tests: Added unit test suite using `bun:test` verifying path resolution and fallbacks.
- Inline Code Block Preservation: Documented and verified that inline code blocks (such as `code block: `let a = 1;``) are preserved as-is without formatting modifications across paragraphs, lists, tables, and fenced markdown blocks.
- Table Cell Inline Code Support: Updated `strip_bold_from_cell` in `src/format/bold_tables.rs` to use `find_code_span_end` to preserve multi-backtick inline code spans within table cells.

### Tests

- Inline Code Block Tests: Added unit tests in `src/format/tests.rs`, `src/format/bold_tables.rs`, and test fixture `test-md/format/inline-code.md` verifying inline code blocks are preserved unchanged.

## [0.2.11] - 2026-09-12

### Added

- ResolvedConfig Struct: Added `ResolvedConfig` struct to aggregate all configuration options into a single typed struct with defaults.
- Config Value Helpers: Added `get_bool_config`, `get_u64_config`, and `get_string_config` helper functions for extracting typed values from JSON config with fallback defaults.
- resolve_config Function: Added `resolve_config` function that builds a `ResolvedConfig` from a JSON value, falling back to defaults for missing or invalid keys.
- Config-Driven Linter: Updated the linter to use `ResolvedConfig` for all rule toggles: `no-hard-tabs`, `first-line-heading`, `no-duplicate-headings`, `blanks-around-headings`, and `line-length` with `max-line-length` support.
- Linter Config Integration: The `validate_markdown_with_config` function now respects all config options to enable/disable individual lint rules.
- Init Subcommand: Added `init` subcommand and `config --init` flag to generate a default `.agent-md.json` configuration file with support for custom paths and `--force` overwrite.

### Fixed

- Inline Code Space Preservation: Preserved consecutive spaces inside inline code spans during formatting with `collapse_spaces`, preventing spans like `` `|  |` `` from being erroneously collapsed to `` `| |` ``.
- Line-Length Code Block Exemption: Moved line-length validation into the primary line-scanning pass, correctly exempting content within code blocks from `max-line-length` warnings.
- Unicode Character Counting: Updated `line-length` checking to count Unicode characters via `chars().count()` rather than raw UTF-8 byte length.
- Duplicate Headings Alias Support: Unified `no-duplicate-heading` (singular) and `no-duplicate-headings` (plural) configuration resolution and rule checking so either alias takes effect.
- CLI Config Passing for Lint: Passed the global `--config` flag to `cmd_lint` and `cmd_lint_file` handlers via `validate_markdown_with_custom_config`.

### Refactor

- Configuration Resolution: Implemented `ResolvedConfig::from_json` with clean closures and combinators, streamlining `resolve_config`, `get_bool_config`, `get_u64_config`, and `get_string_config`.
- Formatter Config Integration: Replaced manual JSON key extraction in `get_format_options` in `src/main.rs` with `resolve_config`.
- Directory Config Search: Extracted `find_config_in_dir` helper in `src/config.rs` to simplify path resolution.

### Tests

- Config Tests: Added 40+ unit tests for `ResolvedConfig`, `resolve_config`, config value helpers, edge cases (invalid JSON, empty files, nonexistent paths, priority ordering, serialization).
- Linter Config Tests: Added 20+ unit tests verifying linter behavior with different config combinations (hard tabs, first-line-heading, duplicate headings, blanks-around-headings, line-length).
- Inline Code Formatting Tests: Added unit tests verifying that spaces inside single and multi-backtick inline code spans are preserved while multiple spaces outside code spans are collapsed.

## [0.2.10] - 2026-09-12

### Added

- Folder Structure Formatting: Added automatic detection and formatting for folder tree structures in code blocks with language `text`, `txt`, or unlabelled.
- Configuration File Support: Added support for reading and resolving configuration files across `.agent-md.json` (highest priority), `agent-md.json`, and `.markdownlint.json` (fallback).
- Config Subcommand: Added `agent-md config` command with `--check` flag to inspect configuration file existence, path, and parsed content.

### Fixed

- Folder Structure Syntax Compaction: Compacted tree branch markers by removing redundant dashes (`├──` to `├─`, `└──` to `└─`), stripping spacer lines consisting solely of vertical bars (`│`), removing spaces between branch markers and file/folder names, and collapsing multiple spaces before comments.

### Tests

- Folder Structure Tests: Added unit tests and integration tests covering language validation, syntax detection, idempotent formatting, nested folder trees, and end-to-end markdown formatting.
- Configuration Tests: Added tests for configuration file priority resolution, existence checks, parsing, and CLI commands.

## [0.2.9] - 2026-08-17

### Fixed

- Empty List Items: Fixed markdown formatter to remove empty list items (e.g. a trailing `- ` line with no content) instead of preserving a dangling marker line.
- Code Block Language in Lists: Auto add `text` language specifier to unlabelled code fences nested inside list items during formatting, matching the existing behavior for top-level code blocks.

### Tests

- Empty List Items: Added 34 unit tests covering marker edge cases (`-`, `*`, `+`, `1.`, `1)`), indentation variants (spaces, tabs), list boundaries (start, middle, end, consecutive, before headings and paragraphs), code block content preservation, consecutive code blocks (unlabelled, mixed languages, separated by horizontal rules), and direct `format_list_items` behavior.

## [0.2.8] - 2026-08-02

### Fixed

- Formatter Header Trailing Colon: Fixed markdown formatter to remove trailing colons (`:`) from heading text (e.g. `## header:` => `## header`).
- Formatter Code Block Language: Auto add `text` language specifier to unlabelled code blocks during formatting (e.g. ` ``` ` => ` ```text `).

## [0.2.7] - 2026-07-28

### Added

- List Bullet Point Unit Tests: Added unit test `test_format_list_item_asterisk_bullet_with_bold` for asterisk bullet items with bold headers (`* **header**: value`).

### Fixed

- List Bullet Point Emphasis Parsing: Fixed an issue where asterisk bullet list items followed by italicized text (e.g., `* *header*: value`) were incorrectly parsed as emphasis wrappers around spaces, causing `* *` to be stripped to a leading space. Opening and closing emphasis and bold markers are now strictly validated against whitespace boundaries.

## [0.2.6] - 2026-07-28

### Added

- Table Formatter Unit Tests: Added unit test `test_format_markdown_table_empty_cell_trailing_spaces` to verify empty cell formatting with trailing spaces.

### Fixed

- Table Empty Cell Formatting: Fixed table row formatting so empty cells format as `| |` (single space) instead of auto-adding an extra space to format as `|  |`.

## [0.2.4] - 2026-05-24

### Added

- Strict Code Block Syntax Validation: Implemented unclosed code block detection to prevent linter and formatter from continuing on malformed markdown documents.

### Fixed

- Lint cascading failures: Halt linting immediately upon encountering an unclosed code block to avoid generating multiple unrelated false-positive style warnings and errors.
- Formatting safeguard: Abort formatting immediately and return a syntax error instead of writing corrupted contents to files.
- Nested lists with code blocks: Fixed a bug where a nested code block inside a list item that contained blank lines was parsed as premature list end, causing the rest of the document to be parsed inside an unclosed outer code block and silently discarded during formatting.

## [0.2.3] - 2026-05-23

### Fixed

- Prevent code blocks nested inside markdown list items from being corrupted during formatting. This ensures their internal relative indentation is preserved and their content is not formatted as markdown text.

## [0.2.0] - 2026-05-18

### Added

- Structured Parser: A new block-based parser in `src/parser.rs` that decomposes Markdown into logical elements (headings, code blocks, tables, lists, paragraphs).
- YAML Frontmatter Support: Automatically extracts and preserves YAML frontmatter at the beginning of documents.
- Configurable Spacing: Added support for `blanks-around-fences` and `blanks-around-lists` options, configurable via `.markdownlint.json`.

### Changed

- Formatting Architecture: Migrated from a line-based state machine to a more robust Parse-then-Format architecture.
- Improved Code Block Formatting: Enhanced handling of blank lines around fenced code blocks and recursive formatting of nested Markdown content.

### Fixed

- More consistent blank line compaction between paragraphs and document blocks.
- 100% test pass rate for existing and new test cases.

## [0.1.10] - 2026-xx-xx

### Features

- Add recursive directory formatting: `agent-md .` or `agent-md fmt <dir>` formats all `.md`/`.markdown` files recursively
- Add unit tests for `collect_markdown_files`
- Add inline documentation for `collapse_spaces_before_comment` and `compact_separator_row`

## [0.1.9] - 2026-05-01

### Features

- Collapse multiple spaces before # comments in bash/sh/zsh/text code blocks

## [0.1.6] - 2026-03-30

### Features

- Enable token-saving format options by default and remove --token-saver flag
- Add code block with nested markdown content to format-all.md test file

### Refactor

- Extract validation rules into separate module

## [0.1.4] - 2026-03-23

### Features

- Add table-trailing-spaces validation rule
- Add --human flag for pretty-printed JSON output

### Documentation

- Add example output for lint command with --human flag

### Tests

- Add comprehensive test coverage for content processing and validation

## [0.1.3] - 2026-03-23

### Features

- Add --human flag for pretty-printed JSON output

### Tests

- Add comprehensive test coverage for content processing and validation

## [0.1.2] - 2026-03-22

### Features

- Enforce ASCII graph detection in code blocks as errors
- Add version flag, logging rules, and improve CLI argument handling
- Add agent-md logo and update Vietnamese README introduction

### Documentation

- Add concrete before/after markdown examples to README files
- Add code formatting to command examples in README files
- Add Vietnamese translation of README
- Add MIT license section to README
- Update README title to emphasize LLM-friendly markdown focus
- Restructure README sections to improve clarity and flow

### Refactor

- Change validation rules from errors to warnings and improve code quality

## [0.1.0] - 2026-03-20

### Features

- Initial release of agent-md (formerly ralph-md)
- Add lint-file command with human-readable output
- Add lint command for markdown validation
- Add README, single H1 validation rule, and markdown writing guide
- Add write-section command for targeted section updates
- Add --field option to read command for direct field extraction
- Add --content/-c flag to read command for section extraction
- Add space-indentation validation rule
- Skip validation inside code blocks and detect multiple violations per line
- Reorganize validation rules documentation with heading structure, code block, and list formatting validators

### Documentation

- Add AGENTS.md with project rules
- Add LLM agent integration guidelines
- Improve installation instructions
- Add no-duplicate-headings rule
- Update simple-tables rule examples

### Refactor

- Rename ralph-md to agent-md
- Flatten project structure
- Remove bold formatting from markdown documentation

### Chore

- Add VS Code settings, project guide, and CI/CD configuration
- Add markdownlint config

## Recent Development (Unreleased)

### 2026-05-20

- Normalize table separator rows: Automatically remove alignment colons (e.g., `|:---|:---|` becomes `|---|---|`) during formatting to save tokens
- Update `simple-tables` lint rule to reject alignment colons as errors
- Update documentation and tests for table normalization

### 2026-05-01

- Fix char-index vs byte-index bug in comment collapsing with Unicode characters
- Extend comment collapsing to `text` code blocks
- Preserve leading indentation for comment-only lines in code blocks

### 2026-04-10

- Update Vietnamese README examples and add markdown code block tests
- Apply formatting rules to markdown code blocks
- Remove extra blank lines throughout Vietnamese README
- Add GitHub repository link to intro blog post
- Expand intro blog with lint rules and VS Code extension details

### 2026-04-09

- Add intro blog post and simplify logo design

### 2026-04-05

- Add VS Code extension for agent-md formatter
- Add stdin formatting support and preserve code block indentation
- Add YAML frontmatter preservation and improve code formatting
- Preserve blank lines before code fences
- Configure language-specific formatters in VS Code settings
- Add MIT license and repository URL to VS Code extension

### 2026-04-04

- Handle empty content before comments in code blocks
- Add comprehensive test coverage for HTML tags in Markdown
- Add test coverage for underscore handling in blockquotes
- Add Setext-style heading detection and validation
- Extract blockquote normalization logic into separate module
- Extract code block formatting logic into separate code_blocks module
- Extract table formatting logic into separate tables module
- Add implicit fmt command when markdown file path provided
- Compact table separator rows to exactly 3 dashes
- Preserve leading whitespace when collapsing spaces

### 2026-04-02

- Add test coverage for validation rules and improve code formatting

### 2026-04-01

- Enable token-saving format options by default

### 2026-03-26

- fmt command: Preserves separator rows and code block content

### 2026-03-24

- Improve table formatting to trim leading and trailing spaces from cells
- Add fmt command to auto-format markdown tables
- Add comprehensive test coverage for table formatting edge cases
