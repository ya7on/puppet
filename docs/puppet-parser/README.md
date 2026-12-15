# puppet-parser

`parse(source)` returns `Result<Document, Vec<Diagnostic>>`. Use
`parse_source(SourceId(n), source)` to attach a specific source ID. The default ID is zero.
The caller supplies UTF-8 text and owns all file I/O.

## Syntax

A Chumsky lexer reads ASCII identifiers, unsigned decimal numbers, colors, quoted strings, punctuation,
whitespace and `//` line comments. Comments stop at any line break recognized
by Chumsky's `Char::is_newline`, matching Ariadne's line numbering.
The lexer carries malformed numbers, colors and strings as a private
`LexErrorKind` in Chumsky errors. The [diagnostic conversion](../../crates/puppet-parser/src/lexer/error.rs)
selects labels and help by kind and keeps the original byte span.
The parser uses the following grammar.

```text
document = (block | constant)*
constant = "const" identifier "=" expression
block    = identifier identifier? "{" item* "}"
item     = block | identifier ":" value
value    = expression | color | string | array
expression = product (("+" | "-") product)*
product  = unary (("*" | "/") unary)*
unary    = "-"* (number | identifier | "(" expression ")")
string   = double-quote character* double-quote
array    = "[" (value ("," value)*)? "]"
color    = "#" hex hex hex hex hex hex
hex      = digit | "a" … "f" | "A" … "F"
identifier = [A-Za-z_][A-Za-z0-9_]*
number   = digit+ ("." digit+)?
digit    = "0" … "9"
```

The [AST](../../crates/puppet-parser/src/ast.rs) stores top-level constants and blocks
in `Document::declarations`. Use `document.blocks()` to iterate over just the blocks.
Each block keeps child blocks and properties
in source order, including duplicates. Names and values carry half-open
UTF-8 byte spans. Parsing accepts identifiers as values, unknown block names,
nested blocks and empty documents. The semantic stage decides which are valid.
`Value::Integer(String)` and `Value::Float(String)` keep the original spelling,
including the sign and all digits. A decimal point distinguishes `1.0` from
`1`. Only the semantic stage converts these strings to machine numbers.

The [expression parser](../../crates/puppet-parser/src/expression.rs)
folds products before sums. Operators at the same level associate to the
left. The lexer treats minus as punctuation, so `1-2` is subtraction.
A unary minus on a number stays with the numeric spelling, including
the minimum signed integer. Bare names still produce `Value::Identifier`.
A compound expression stores spanned operands and operators in postfix
order, so long chains require no recursive evaluation or drop. Each
`Constant` has a name and a numeric expression. The parser rejects the
constant names `const`, `true` and `false`.

`Value::String(String)` holds decoded, single-line UTF-8 text between double quotes.
Only `\"` and `\\` are valid escapes. The span includes both delimiters.
Comment markers in strings are literal. Invalid escapes and line breaks give `P001`.

`Value::Color([u8; 3])` holds the RGB bytes of a `#RRGGBB` literal.
The lexer uses `hex` to decode directly into three bytes and retains
the original spelling for syntax diagnostics. Color syntax is independent
of property names. A malformed color produces one `P001` covering the
candidate, including a glued identifier or extra digits.
The lexer leaves references as `Value::Identifier` for semantic analysis.

The lexer reports `P001` on the entire malformed literal when a letter,
underscore or extra decimal point follows a number, as in `1height`, `10cm`,
`1e3` or `1.2.3`. Exponents remain invalid. The lexer includes the sign and
digits in the same diagnostic span for forms such as `1e+3` and `1.5E-10`.
Whitespace, comments and delimiters can end numbers.
Braces and colons can touch adjacent tokens, as in `Sphere{radius:1 position_x:-2}`.
Square brackets delimit arrays. `Value::Array` preserves element order
and each element's own span, including for nested arrays. Element types
and lengths belong to semantic analysis. Brackets can touch other tokens.
Separate elements with exactly one comma at every depth. Whitespace and
comments can surround the comma. Empty arrays and single elements need
no comma. Leading, trailing and repeated commas produce `P001`.

## Diagnostics

[`DiagnosticCode`](../../crates/puppet-parser/src/diagnostics.rs) defines
the seven error classes and the unused material warning. The renderer uses
`DiagnosticCode::severity()` to choose a red `error[P…]` or yellow `warning[W001]`
header. A `Diagnostic` pairs a typed code with a
message, primary byte span and label. Use `with_help` for a static or generated
suggestion and `with_note` for context. Read the suggestion as an optional
string slice with `error.help.as_deref()`.
Compare `error.code` with an enum variant in Rust. Its `Display` value is
the code printed in the CLI header. `error.code.documentation_url()` appends
the lowercase code as a fragment to `DiagnosticCode::CATALOG_URL`. Both renderers
include this link in the help section even without a suggested fix.

The parser uses `DiagnosticCode::InvalidSyntax` (`P001`) for lexical errors,
unexpected tokens and combined block, array and parenthesis nesting beyond 32 levels.
Pass the original text to `write_diagnostics` so Ariadne can index its lines
once for the whole batch. The alias `write_errors` remains available.
Diagnostics appear in the order supplied. Use `write_error` for a single diagnostic.
For duplicates, `with_previous` marks the first declaration. For other
relationships, `with_related` attaches a custom label to a span before or after
the primary span. The header identifies the primary location and the excerpt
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
