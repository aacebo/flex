# Workspace Code Style

This document describes common patterns in the workspace. Follow the surrounding file when a local pattern differs. Explicit task instructions take precedence over these conventions.

## Formatting and Spacing

- Follow `rustfmt.toml`: Rust 2024, a 130-character maximum width, and field initialization shorthand. Use four-space indentation, LF line endings, and a final newline, as specified in `.editorconfig`.
- Separate imports, items, methods, and logical phases of a function with one blank line. Keep closely related declarations or assignments together without blank lines between each statement.
- Separate a control-flow block from the preceding and following statements with a blank line, including between consecutive `if` or `if let` blocks. This includes guards, loops, and `match` expressions used as statements. Do not insert blank lines inside a short block solely to pad it.
- Keep a final expression directly after the preceding statement when it completes the same operation; separate it when it begins a distinct phase. Use early returns for validation and exceptional cases.
- Let rustfmt lay out long signatures, method chains, match arms, and struct literals. Put attributes immediately above the item or field they apply to; adjacent attributed fields are often separated by a blank line.

## Names and Imports

- Use `snake_case` for files, modules, functions, variables, and fields; `UpperCamelCase` for types, traits, and enum variants; and `SCREAMING_SNAKE_CASE` for constants and statics.
- Name values for their role in the local operation: examples include `ctx`, `options`, `input`, `model`, `row`, `value`, `out`, and `id`. Use domain-specific names when they distinguish values. Short names such as `v` or `s` occur in small closures and serialization implementations.
- Group related imports with braces when useful. Common groups are standard library, external crates, and `crate` or `super` imports, separated by blank lines; follow the file's existing order and grouping rather than imposing a new order.
- Prefer established crate paths and local module imports. Binary crates commonly access workspace facilities through the `nim` facade; library crates use their direct dependencies.
- Peer modules must not re-export each other's contents. A parent module may re-export its child modules' contents. Import peer items directly from their owning module or an established parent export.

## APIs and Implementations

- Avoid indirection unless it serves a purpose; put behavior directly in its implementation instead of adding functions that only delegate or are only called by a wrapper.
- Keep implementation details private or `pub(crate)` and expose the types, modules, constructors, and methods needed by callers. Follow the existing visibility of the owning module rather than adding public wrappers by default.
- Preserve the surrounding async API shape. Where traits return boxed futures, use the existing boxed-future pattern and explicit lifetimes; use `.await` at asynchronous call sites.
- Match existing derives and serde attributes for neighboring types. State IDs are UUID-backed newtypes with prefixed string representations and conversions to and from UUIDs.
