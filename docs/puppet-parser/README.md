# puppet-parser

This library parses Puppet source text with `chumsky` and renders diagnostics
with `ariadne`. The [public API](../../crates/puppet-parser/src/lib.rs) takes
in-memory text. The caller loads the file.

## Parsing source text

`parse(source)` returns `Result<Document, Vec<ParseError<'_>>>`. The grammar
accepts empty or whitespace-only input. Any other character triggers a syntax error.

## Reporting errors

`write_error(writer, filename, source, error)` writes one diagnostic to a value
that implements `std::io::Write`. Error spans use UTF-8 byte offsets. Pass the
exact text you supplied to `parse`, including all spaces and line breaks.

```rust
use puppet_parser::{parse, write_error};

fn main() -> std::io::Result<()> {
    let source = "\n  ?";
    if let Err(errors) = parse(source) {
        let mut stderr = std::io::stderr().lock();
        for error in errors {
            write_error(&mut stderr, "example.puppet", source, &error)?;
        }
    }
    Ok(())
}
```

The diagnostic points to `?` at line 2, column 3. Run `cargo test -p puppet-parser`
to test the parser.
