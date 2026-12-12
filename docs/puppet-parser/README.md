# puppet-parser

`parse(source)` returns `Result<Document, Vec<Diagnostic>>`. Use
`parse_source(SourceId(n), source)` to attach a specific source ID. The default ID is zero.
The caller supplies UTF-8 text and owns all file I/O.

## Syntax

A Chumsky lexer reads ASCII identifiers, signed decimal numbers, punctuation,
whitespace and `//` line comments. Comments stop at any line break recognized
by Chumsky's `Char::is_newline`, matching Ariadne's line numbering.
The parser uses the following grammar.

```text
document = block*
block    = identifier identifier? "{" item* "}"
item     = block | identifier ":" value
value    = number | identifier | "[" (value ("," value)* ","?)? "]"
```

The [AST](../../crates/puppet-parser/src/ast.rs) keeps blocks, properties and array
elements in source order, including duplicates. Names, values and individual array
elements carry half-open UTF-8 byte spans. Parsing accepts unknown block names,
nested blocks and empty documents. The semantic stage decides which are valid.
The AST distinguishes a nonzero decimal that rounds to zero at `f64` precision
(`Value::NumberUnderflow`) from an exact zero (`Value::Number(0.0)`).

## Diagnostics

`P0100` identifies a lexical error and `P0200` a syntax error. Combined block and
array nesting is limited to 32 levels (`P0201`). Pass the original
text to `write_errors` so Ariadne can index its lines once for the whole batch.
Diagnostics appear in the order supplied. Use `write_error` for a single diagnostic.
For duplicate declarations, one header identifies the duplicate. The excerpt
shows both labels in source order.

```rust
use puppet_parser::{parse, write_errors};

fn main() -> std::io::Result<()> {
    let source = "\n  ?";
    if let Err(errors) = parse(source) {
        write_errors(std::io::stderr().lock(), "example.puppet", source, &errors)?;
    }
    Ok(())
}
```

The diagnostic points to `?` at line 2, column 3. Run `cargo test -p puppet-parser`
to test the parser.
