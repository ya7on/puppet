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
        assert!(parse(source).unwrap().declarations.is_empty());
    }
}

#[test]
fn comments_end_at_every_line_break_recognized_by_diagnostics() {
    for end in [
        "\n", "\r", "\r\n", "\x0b", "\x0c", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        let source = format!("Box a {{}} // ignored\u{2003}text{end}Box b {{}}");
        let doc = parse(&source).unwrap();
        assert_eq!(doc.blocks().count(), 2, "line break {end:?}");
        let name = doc.blocks().nth(1).unwrap().name.as_ref().unwrap();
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
    let source = "// \u{1f4e6}\nmodel body { x: -3.25 part { a: ref_name } x: 4 }\nBox {}";
    let doc = parse_source(SourceId(7), source).unwrap();
    assert_eq!(doc.blocks().count(), 2);
    assert!(doc.blocks().nth(1).unwrap().name.is_none());
    let model = doc.blocks().next().unwrap();
    assert_eq!(model.kind.inner, "model");
    assert_eq!(model.name.as_ref().unwrap().inner, "body");
    assert_eq!(model.body.len(), 3);
    let Item::Property(prop) = &model.body[0].inner else {
        panic!()
    };
    assert_eq!(prop.name.inner, "x");
    assert_eq!(prop.value.inner, Value::Float("-3.25".into()));
    assert_eq!(prop.value.span.context, SourceId(7));
    assert_eq!(&source[prop.value.span.into_range()], "-3.25");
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
        ("Box { x: 1, y: 2 }", ","),
        ("Box { x: 1] }", "]"),
        ("Box { width: }", "}"),
        ("Box first extra {}", "extra"),
        ("Box { x: 1  // missing brace", ""),
    ] {
        let errors = parse(source).unwrap_err();
        let error = &errors[0];
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax, "{error:?}");
        assert_eq!(&source[error.span.into_range()], expected, "{error:?}");
        if expected == "," {
            assert!(error.help.as_deref().unwrap().contains("whitespace"));
        }
        if expected.is_empty() {
            assert_eq!(error.span.start, source.len());
        }
    }
}

#[test]
fn rejects_excessive_nesting_before_recursive_parsing() {
    let nested = |levels| format!("{}{}", "Box {".repeat(levels), "}".repeat(levels));
    parse(&nested(32)).unwrap();
    let source = nested(1000);
    let error = &parse(&source).unwrap_err()[0];
    assert_eq!(error.code, DiagnosticCode::InvalidSyntax);
    assert_eq!(error.span.start, "Box {".len() * 32 + 4);
    assert_eq!(&source[error.span.into_range()], "{");
}

#[test]
fn duplicate_diagnostic_marks_both_declarations() {
    let source = "Box a {}\n  Box a {}";
    let doc = parse(source).unwrap();
    let name_span = |i: usize| doc.blocks().nth(i).unwrap().name.as_ref().unwrap().span;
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
    let first = doc.blocks().next().unwrap().name.as_ref().unwrap().span;
    let second = doc.blocks().nth(1).unwrap().name.as_ref().unwrap().span;
    let errors = [
        puppet_parser::Diagnostic::new(
            DiagnosticCode::DuplicateDeclaration,
            second,
            "Duplicate name 'a'",
        )
        .with_previous(first),
        puppet_parser::Diagnostic::new(
            DiagnosticCode::MissingDeclaration,
            doc.blocks().next().unwrap().kind.span,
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

#[test]
fn preserves_literal_kinds_and_exact_spellings_beyond_machine_ranges() {
    let huge = "9".repeat(400);
    let small = format!("-0.{}1", "0".repeat(400));
    let source = format!("Box{{a:-0001 b:1 c:1.0 d:-0.00 e:{huge} f:{small}}}");
    let doc = parse(&source).unwrap();
    let values: Vec<_> = doc
        .blocks()
        .next()
        .unwrap()
        .body
        .iter()
        .map(|item| {
            let Item::Property(prop) = &item.inner else {
                panic!()
            };
            prop.value.inner.clone()
        })
        .collect();
    assert_eq!(
        values,
        [
            Value::Integer("-0001".into()),
            Value::Integer("1".into()),
            Value::Float("1.0".into()),
            Value::Float("-0.00".into()),
            Value::Integer(huge),
            Value::Float(small),
        ]
    );
}

#[test]
fn malformed_numbers_have_independent_literal_spans() {
    for (body, literals) in [
        ("width:1height:2depth:3", &["1height", "2depth"][..]),
        (
            "x:10cm y:1e3 z:12abc width:1.2.3",
            &["10cm", "1e3", "12abc", "1.2.3"],
        ),
        ("x:1e-3 y:1e+3 z:1.5E-10", &["1e-3", "1e+3", "1.5E-10"]),
        ("width:-2.0_name height:3..4", &["2.0_name", "3..4"]),
    ] {
        let source = format!("// 📦\nBox{{{body}}}");
        let errors = parse_source(SourceId(12), &source).unwrap_err();
        assert_eq!(errors.len(), literals.len(), "{body}: {errors:?}");
        for (error, literal) in errors.iter().zip(literals) {
            assert_eq!(error.code, DiagnosticCode::InvalidSyntax);
            assert!(error.message.contains("Malformed numeric literal"));
            assert!(error.message.contains(literal), "{literal}: {error:?}");
            assert_eq!(error.span.context, SourceId(12));
            assert_eq!(&source[error.span.into_range()], *literal);
            assert!(error.help.as_deref().unwrap().contains("whitespace"));
        }
    }
}

#[test]
fn numbers_can_touch_comments_and_delimiters() {
    let source = "Box{y:-2.5 width:1// hi\nheight:2\u{2003}depth:3}Box{}";
    let doc = parse(source).unwrap();
    assert_eq!(doc.blocks().count(), 2);
    assert_eq!(doc.blocks().next().unwrap().body.len(), 4);
}

#[test]
fn colors_are_generic_values_with_their_own_spans() {
    let source = "// 📦\nThing{tint:#01aBF0// comment\n}";
    let doc = parse_source(SourceId(9), source).unwrap();
    let Item::Property(prop) = &doc.blocks().next().unwrap().body[0].inner else {
        panic!()
    };
    assert_eq!(prop.value.inner, Value::Color([1, 171, 240]));
    assert_eq!(prop.value.span.context, SourceId(9));
    assert_eq!(&source[prop.value.span.into_range()], "#01aBF0");
}

#[test]
fn unexpected_color_keeps_its_mixed_case_spelling_in_diagnostics() {
    let source = "Thing {#a1BcD2}";
    let errors = parse(source).unwrap_err();
    let [error] = errors.as_slice() else {
        panic!("expected a single syntax error, got {errors:?}");
    };
    assert_eq!(
        error.code,
        DiagnosticCode::InvalidSyntax,
        "unexpected color"
    );
    assert!(error.message.contains("#a1BcD2"), "{}", error.message);
}

#[test]
fn rejects_invalid_colors_as_one_literal() {
    for literal in [
        "#",
        "#fff",
        "#000000FF",
        "#ZZZZZZ",
        "#123456x",
        "#123456.0",
        "#12é456",
        "#12é45",
    ] {
        let source = format!("Thing {{ tint:{literal}}}");
        let errors = parse(&source).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        let error = &errors[0];
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax);
        assert_eq!(&source[error.span.into_range()], literal);
        assert!(error.label.contains("#RRGGBB"));
    }
}

#[test]
fn arrays_preserve_element_spans_and_literal_kinds() {
    let source = "Shape { data: [ [], // row\n [-2,3.0], #abcdef,name ] }";
    let doc = parse(source).unwrap();
    let Item::Property(prop) = &doc.blocks().next().unwrap().body[0].inner else {
        panic!()
    };
    let Value::Array(items) = &prop.value.inner else {
        panic!()
    };
    assert_eq!(
        items
            .iter()
            .map(|item| &source[item.span.into_range()])
            .collect::<Vec<_>>(),
        ["[]", "[-2,3.0]", "#abcdef", "name"],
        "array element spans"
    );
    let Value::Array(row) = &items[1].inner else {
        panic!()
    };
    assert_eq!(row[1].inner, Value::Float("3.0".into()), "decimal spelling");
    assert_eq!(&source[row[0].span.into_range()], "-2", "signed coordinate");
    assert!(
        parse("Shape { data:[#ffffff] }").is_ok(),
        "closing bracket ends a color"
    );
}

#[test]
fn array_nesting_counts_toward_the_block_limit() {
    let nested = |depth| {
        format!(
            "Shape {{ data:{}{} }}",
            "[".repeat(depth),
            "]".repeat(depth)
        )
    };
    parse(&nested(31)).unwrap();
    let error = &parse(&nested(1000)).unwrap_err()[0];
    assert!(error.message.contains("32 levels"), "{error:?}");
    assert_eq!(
        error.span.start,
        "Shape { data:".len() + 31,
        "first excessive bracket"
    );
}

#[test]
fn unfinished_arrays_suggest_the_closing_bracket() {
    for source in [
        "Shape { data:[1",
        "Shape { data:[1, 2}",
        "Shape { data:[[1]",
    ] {
        let error = &parse(source).unwrap_err()[0];
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax, "{source}");
        assert!(
            error.help.as_deref().unwrap().contains("']'"),
            "{source}: {error:?}"
        );
    }
}

#[test]
fn commas_separate_elements_at_every_array_depth() {
    parse("Shape { data:[[],[1,-2], [1 // row\n, -2],\"a,b\"] }").unwrap();
    for (array, token) in [
        ("[1 2]", "2"),
        ("[one two]", "two"),
        ("[1// comment\n2]", "2"),
        ("[[1,2][3,4]]", "["),
        ("[[1,2] [3,4]]", "["),
        ("[,]", ","),
        ("[,1]", ","),
        ("[1,,2]", ","),
        ("[1,]", "]"),
        ("[[1],]", "]"),
    ] {
        let source = format!("Shape {{ data:{array} }}");
        let error = &parse(&source).unwrap_err()[0];
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax, "{array}");
        assert_eq!(&source[error.span.into_range()], token, "{array}");
        assert!(
            error.help.as_deref().unwrap().contains("comma"),
            "{error:?}"
        );
    }
}

#[test]
fn strings_preserve_unicode_comments_escapes_and_byte_ranges() {
    let text = r#""é // [\"eye\"] \\""#;
    let doc = parse(&format!("Test {{ value: {text} }}")).unwrap();
    let Item::Property(prop) = &doc.blocks().next().unwrap().body[0].inner else {
        panic!()
    };
    assert_eq!(
        prop.value.inner,
        Value::String("é // [\"eye\"] \\".into()),
        "decoded value"
    );
    assert_eq!(
        prop.value.span.into_range(),
        14..14 + text.len(),
        "quoted span"
    );
}

#[test]
fn malformed_or_glued_strings_fail_during_parsing() {
    for input in [
        r#""unfinished"#,
        r#""bad\q""#,
        "\"two\nlines\"",
        r#""first""second""#,
    ] {
        let errors = parse(&format!("Test {{ value: [{input}] }}")).unwrap_err();
        assert_eq!(errors[0].code, DiagnosticCode::InvalidSyntax, "{input}");
    }
}

#[test]
fn string_errors_explain_delimiters_and_escaping() {
    for source in [
        r#"Track {parameter:"oops"#,
        "Track {parameter:\"a\nb\"}",
        r#"Track {parameter:"a\q"}"#,
    ] {
        let errors = parse(source).unwrap_err();
        assert!(errors[0].message.contains("string"), "{source} {errors:?}");
        assert!(
            errors[0].help.as_deref().unwrap().contains("Escape"),
            "{source}"
        );
    }
}

#[test]
fn mixed_bad_literals_keep_their_own_spans_and_hints_in_source_order() {
    let source = "// café\nShape { x:1cm tint:#12é456 y:3..4 }";
    let errors = parse_source(SourceId(42), source).unwrap_err();
    let cases = [
        (
            "1cm",
            "unexpected suffix",
            "expected a number like 1 or -0.5",
            "Omit units",
        ),
        (
            "#12é456",
            "Malformed color literal",
            "expected #RRGGBB",
            "Use exactly six",
        ),
        (
            "3..4",
            "one decimal point",
            "expected a number like 1 or -0.5",
            "Omit units",
        ),
    ];
    assert_eq!(
        errors.len(),
        cases.len(),
        "one report per malformed literal"
    );
    for (error, (literal, reason, label, hint)) in errors.iter().zip(cases) {
        assert_eq!(error.code, DiagnosticCode::InvalidSyntax, "{literal}");
        assert_eq!(error.span.context, SourceId(42), "source for {literal}");
        assert_eq!(
            &source[error.span.into_range()],
            literal,
            "range for {literal}"
        );
        assert!(
            error.message.contains(reason),
            "{literal}: {}",
            error.message
        );
        assert_eq!(error.label, label, "label for {literal}");
        assert!(
            error.help.as_deref().unwrap().starts_with(hint),
            "help for {literal}"
        );
    }
}
