use puppet_core::{analyze, check, check_with_textures};
use puppet_parser::{DiagnosticCode, parse};

#[test]
fn cycles_point_to_the_closing_input_even_on_unused_branches() {
    for (graph, reference) in [
        ("Blend pass {a:n b:pass}", "pass"),
        ("Blend first {a:n b:other} Mix other {a:first b:n}", "first"),
        ("Mix looped {a:looped b:n}", "looped"),
        ("Mix first {a:n b:other} Mix other {a:n b:first}", "first"),
        (
            "Mix one {a:two b:n} Mix two {a:three b:n} Mix three {a:one b:n}",
            "one",
        ),
    ] {
        let source = format!(r#"WhiteNoise n {{}} Texture {{input:n output:"a.png"}} {graph}"#);
        let doc = parse(&source).unwrap();
        let errors = check_with_textures(&doc).unwrap_err();
        assert_eq!(errors, analyze(&doc).unwrap_err(), "{graph}");
        let error = &errors[0];
        assert_eq!(error.code, DiagnosticCode::InvalidValue, "{graph}");
        assert_eq!(
            error.span.start,
            source.rfind(reference).unwrap(),
            "{graph}"
        );
        assert_eq!(
            &source[error.span.start..error.span.end],
            reference,
            "{graph}"
        );
        assert!(error.message.contains("cycle"), "{graph}: {error:?}");
    }
}

#[test]
fn blend_and_mix_require_typed_inputs_and_only_mix_accepts_a_unit_factor() {
    for (node, text) in [
        ("Blend {a:n}", "'b'"),
        ("Blend {b:n}", "'a'"),
        ("Blend {a:n b:s}", "Expected TextureNode"),
        ("Blend {a:n b:n factor:0.5}", "Unknown property"),
        ("Mix {a:n}", "'b'"),
        ("Mix {b:n}", "'a'"),
        ("Mix {a:n b:s}", "Expected TextureNode"),
        ("Mix {a:n b:n factor:-0.01}", "at least 0"),
        ("Mix {a:n b:n factor:1.01}", "at most 1"),
    ] {
        let doc = parse(&format!("WhiteNoise n {{}} Sphere s {{radius:1}} {node}")).unwrap();
        let errors = check(&doc).unwrap_err();
        assert!(errors[0].message.contains(text), "{node}: {errors:?}");
    }
}
