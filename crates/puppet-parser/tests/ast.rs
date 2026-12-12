use puppet_parser::{
    DiagnosticCode,
    ast::{Item, Value},
    parse, parse_source,
    span::SourceId,
    write_error, write_errors,
};

#[test]
fn accepts_empty_documents() {
    for source in ["", " \n\t", " // nothing here\n // eof"] {
        assert!(parse(source).unwrap().blocks.is_empty());
    }
}

#[test]
fn comments_end_at_every_line_break_recognized_by_diagnostics() {
    for end in [
        "\n", "\r", "\r\n", "\x0b", "\x0c", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        let source = format!("Box a {{}} // ignored\u{2003}text{end}Box b {{}}");
        let doc = parse(&source).unwrap();
        assert_eq!(doc.blocks.len(), 2, "line break {end:?}");
        let name = doc.blocks[1].name.as_ref().unwrap();
        assert_eq!(name.inner, "b");
        assert_eq!(&source[name.span.into_range()], "b");

        let invalid = format!("// comment{end}@");
        let errors = parse(&invalid).unwrap_err();
        let mut output = Vec::new();
        write_error(&mut output, "lines.puppet", &invalid, &errors[0]).unwrap();
        let report = String::from_utf8(output).unwrap();
        assert!(report.contains("lines.puppet:2:1"), "{end:?} {report}");
    }
}

#[test]
fn preserves_order_nesting_and_byte_spans_without_knowing_the_schema() {
    let source = "// \u{1f4e6}\nmodel body { x: [2, -3.25, 0,] part { a: ref_name } x: 4 }\nBox {}";
    let doc = parse_source(SourceId(7), source).unwrap();
    assert_eq!(doc.blocks.len(), 2);
    assert!(doc.blocks[1].name.is_none());
    let model = &doc.blocks[0];
    assert_eq!(model.kind.inner, "model");
    assert_eq!(model.name.as_ref().unwrap().inner, "body");
    assert_eq!(model.body.len(), 3);
    let Item::Property(prop) = &model.body[0].inner else {
        panic!()
    };
    assert_eq!(prop.name.inner, "x");
    let Value::Array(values) = &prop.value.inner else {
        panic!()
    };
    assert_eq!(values.len(), 3);
    assert_eq!(values[1].inner, Value::Number(-3.25));
    assert_eq!(values[1].span.context, SourceId(7));
    assert_eq!(&source[values[1].span.into_range()], "-3.25");
    let Item::Block(child) = &model.body[1].inner else {
        panic!()
    };
    assert_eq!(child.kind.inner, "part");
    let Item::Property(prop) = &child.body[0].inner else {
        panic!()
    };
    assert_eq!(prop.value.inner, Value::Identifier("ref_name".into()));
    assert_eq!(&source[model.body[2].span.into_range()], "x: 4");
}

#[test]
fn reports_utf8_source_positions() {
    let source = "\n\u{2003}\u{044f}";
    let errors = parse(source).unwrap_err();
    assert_eq!(errors[0].span.into_range(), 4..6);
    let mut output = Vec::new();
    write_error(&mut output, "test.puppet", source, &errors[0]).unwrap();
    let report = String::from_utf8(output).unwrap();
    assert!(
        report.contains("P001") && report.contains("test.puppet:2:2"),
        "{report}"
    );
}

#[test]
fn syntax_diagnostics_distinguish_stray_characters_and_incomplete_tokens() {
    for (input, detail) in [
        ("@", "Unrecognized character '@'"),
        ("1.", "digit"),
        ("/", "'/'"),
    ] {
        let error = &parse(input).unwrap_err()[0];
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax);
        assert!(error.message.contains(detail), "{error:?}");
        assert!(error.help.is_some());
    }
}

#[test]
fn syntax_errors_point_to_the_offending_token_or_eof() {
    for (source, expected) in [
        ("Box { position: [1 2,3] }", "2"),
        ("Box { width: }", "}"),
        ("Box first extra {}", "extra"),
        ("Box { position: [1,2,3]  // missing brace", ""),
    ] {
        let errors = parse(source).unwrap_err();
        let error = &errors[0];
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax, "{error:?}");
        assert_eq!(&source[error.span.into_range()], expected, "{error:?}");
        if expected.is_empty() {
            assert_eq!(error.span.start, source.len());
        }
    }
}

#[test]
fn rejects_excessive_nesting_before_recursive_parsing() {
    let source = format!(
        "Box {{ position: {}0{} }}",
        "[".repeat(1000),
        "]".repeat(1000)
    );
    let error = &parse(&source).unwrap_err()[0];
    assert_eq!(error.code, DiagnosticCode::InvalidSyntax);
    assert_eq!(&source[error.span.into_range()], "[");
}

#[test]
fn duplicate_diagnostic_marks_both_declarations() {
    let source = "Box a {}\n  Box a {}";
    let doc = parse(source).unwrap();
    let name_span = |i: usize| doc.blocks[i].name.as_ref().unwrap().span;
    let error = puppet_parser::Diagnostic::new(
        DiagnosticCode::DuplicateDeclaration,
        name_span(1),
        "Duplicate name 'a'",
    )
    .with_previous(name_span(0));
    let mut output = Vec::new();
    write_error(&mut output, "names.puppet", source, &error).unwrap();
    let report = String::from_utf8(output).unwrap();
    assert_eq!(report.matches("names.puppet:").count(), 1, "{report}");
    assert!(report.contains("names.puppet:2:7"), "{report}");
    assert!(report.contains("https://ya7on.github.io/puppet/errors.html#p002"));
    let (first, duplicate) = report.split_once("first declared here").unwrap();
    assert!(first.contains("1 │"), "{report}");
    assert!(
        duplicate.contains("2 │") && duplicate.contains("here"),
        "{report}"
    );
}

#[test]
fn batch_preserves_report_order_and_labels_across_utf8_lines() {
    let source = "// \u{1f4e6}\nBox a {}\nBox a {}";
    let doc = parse(source).unwrap();
    let first = doc.blocks[0].name.as_ref().unwrap().span;
    let second = doc.blocks[1].name.as_ref().unwrap().span;
    let errors = [
        puppet_parser::Diagnostic::new(
            DiagnosticCode::DuplicateDeclaration,
            second,
            "Duplicate name 'a'",
        )
        .with_previous(first),
        puppet_parser::Diagnostic::new(
            DiagnosticCode::MissingDeclaration,
            doc.blocks[0].kind.span,
            "Missing width",
        ),
    ];
    let mut expected = Vec::new();
    for error in &errors {
        write_error(&mut expected, "boxes.puppet", source, error).unwrap();
    }
    let mut output = Vec::new();
    write_errors(&mut output, "boxes.puppet", source, &errors).unwrap();
    assert_eq!(output, expected);
}

#[test]
fn empty_batch_writes_nothing() {
    let mut output = Vec::new();
    write_errors(&mut output, "empty.puppet", "", &[]).unwrap();
    assert!(output.is_empty());
}

#[test]
fn batch_propagates_write_failures() {
    let errors = parse("?").unwrap_err();
    let error = write_errors(&mut [0u8; 1][..], "bad.puppet", "?", &errors).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
}
