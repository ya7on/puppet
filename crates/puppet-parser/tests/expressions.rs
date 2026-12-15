use puppet_parser::{DiagnosticCode, parse, parse_source, span::SourceId};

#[test]
fn definitions_preserve_operand_and_operator_spans() {
    let source = "// café\nconst size = -gap + 3*(width-0.04) // size\nBox {}";
    let doc = parse_source(SourceId(7), source).unwrap();
    let def = &doc.constants[0];
    assert_eq!(
        &source[def.span.into_range()],
        "const size = -gap + 3*(width-0.04)",
        "whole declaration"
    );
    assert_eq!(&source[def.name.span.into_range()], "size", "name");
    assert_eq!(
        &source[def.value.span.into_range()],
        "-gap + 3*(width-0.04)",
        "initializer"
    );
    let spans = def
        .value
        .terms()
        .iter()
        .map(|t| {
            assert_eq!(t.span.context, SourceId(7), "source identity");
            &source[t.span.into_range()]
        })
        .collect::<Vec<_>>();
    assert_eq!(
        spans,
        ["gap", "-", "3", "width", "0.04", "-", "*", "+"],
        "operand order"
    );
}

#[test]
fn incomplete_expressions_and_non_numeric_definitions_fail_at_parse_time() {
    for source in [
        "const",
        "const = 2",
        "const x: 3",
        "const x =",
        "const x = 1+",
        "const x = ()",
        "const x=(1",
        "const x = 1 ** 3",
        "const x=+2",
        "const x = [1, 2]",
        "const x=#aabbcc",
        "const x=\"oops\"",
        "const true=1",
        "const false=2",
        "const const=3",
        "Box {const x=1}",
        "Box {width: 1 + }",
        "const x=1;",
        "const x=1e-2",
        "const x=1, const y=2",
    ] {
        assert_eq!(
            parse(source).unwrap_err()[0].code,
            DiagnosticCode::InvalidSyntax,
            "{source}"
        );
    }
}

#[test]
fn parentheses_share_the_nesting_limit_with_blocks_and_arrays() {
    let nested = |depth| {
        format!(
            "Shape {{ data:[{}1{}] }}",
            "(".repeat(depth),
            ")".repeat(depth)
        )
    };
    parse(&nested(30)).expect("32 combined levels");
    let source = nested(1000);
    let err = &parse(&source).unwrap_err()[0];
    assert_eq!(
        err.span.start,
        "Shape { data:[".len() + 30,
        "first excessive parenthesis"
    );
    assert!(err.message.contains("32 levels"), "{err:?}");
}
