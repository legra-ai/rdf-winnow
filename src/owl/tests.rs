//! Partial input ends inside a token → `Incomplete`; invalid input →
//! `Backtrack`; complete input → the token.

use winnow::Partial;
use winnow::error::ErrMode;
use winnow::stream::StreamIsPartial;

use super::*;
use crate::{Input, RdfResult};

fn partial(bytes: &[u8]) -> Input<'_> {
    Partial::new(bytes)
}

fn complete(bytes: &[u8]) -> Input<'_> {
    let mut input = Partial::new(bytes);
    let _ = input.complete();
    input
}

fn incomplete<T>(result: RdfResult<T>) -> bool {
    matches!(result.err(), Some(ErrMode::Incomplete(_)))
}

fn invalid<T>(result: RdfResult<T>) -> bool {
    matches!(result.err(), Some(ErrMode::Backtrack(_)))
}

#[test]
fn full_iris_are_validated_absolute_iris() {
    let mut input = partial(b"<http://example.org/a#b> ");
    assert_eq!(
        full_iri(&mut input).unwrap().as_str(),
        "http://example.org/a#b"
    );
    assert_eq!(&*input, b" ");
    assert!(incomplete(full_iri(&mut partial(b"<http://exa"))));
    assert!(invalid(full_iri(&mut complete(b"<http://exa"))));
    assert!(invalid(full_iri(&mut partial(b"<relative/path> "))));
    assert!(invalid(full_iri(&mut partial(b"<http://a b> "))));
    assert!(invalid(full_iri(&mut partial(b"ex:a "))));
}

#[test]
fn owl_names_split_prefix_and_local() {
    let name = owl_name(&mut partial(b"ex:Person)")).unwrap();
    let OwlName::Prefixed(name) = name else {
        panic!("{name:?}")
    };
    assert_eq!((name.prefix(), name.local()), ("ex", "Person"));
    let name = owl_name(&mut partial(b":Person ")).unwrap();
    assert!(matches!(name, OwlName::Prefixed(n) if n.prefix().is_empty()));
    let name = owl_name(&mut partial(b"SubClassOf: ")).unwrap();
    assert!(matches!(name, OwlName::Prefixed(n) if n.is_namespace()));
    assert_eq!(
        owl_name(&mut partial(b"some ")).unwrap(),
        OwlName::Bare("some")
    );
    assert_eq!(
        owl_name(&mut partial(b"1st ")).unwrap(),
        OwlName::Bare("1st")
    );
    assert_eq!(
        owl_name(&mut partial("é.x ".as_bytes())).unwrap(),
        OwlName::Bare("é.x")
    );
}

#[test]
fn owl_names_wait_for_more_input_inside_the_token() {
    assert!(incomplete(owl_name(&mut partial(b"ex"))));
    assert!(incomplete(owl_name(&mut partial(b"ex:Pers"))));
    assert!(incomplete(owl_name(&mut partial(b"ex:a."))));
    assert!(incomplete(owl_name(&mut partial(&"é".as_bytes()[..1]))));
    let name = owl_name(&mut complete(b"ex:a.")).unwrap();
    assert!(matches!(name, OwlName::Prefixed(n) if n.local() == "a"));
    assert!(invalid(owl_name(&mut partial(b"-a "))));
}

#[test]
fn sparql_names_keep_escapes() {
    let name = sparql_prefixed_name(&mut partial(b"ex:a\\.b%20 ")).unwrap();
    assert!(matches!(name, OwlName::Prefixed(n) if n.local() == "a\\.b%20"));
    assert!(invalid(sparql_prefixed_name(&mut partial(b"1a "))));
}

#[test]
fn quoted_strings_accept_only_quote_and_backslash_escapes() {
    let quoted = quoted_string(&mut partial(br#""a \"b\" \\ c"@en"#)).unwrap();
    assert_eq!(quoted.raw(), r#"a \"b\" \\ c"#);
    assert_eq!(quoted.value(), r#"a "b" \ c"#);
    assert!(
        !quoted_string(&mut partial(b"\"plain\" "))
            .unwrap()
            .has_escapes()
    );
    assert!(incomplete(quoted_string(&mut partial(b"\"open"))));
    assert!(incomplete(quoted_string(&mut partial(b"\"open\\"))));
    assert!(invalid(quoted_string(&mut complete(b"\"open"))));
    assert!(invalid(quoted_string(&mut partial(b"\"bad \\n\" "))));
    assert!(invalid(quoted_string(&mut partial(b"\"\xff\" "))));
}

#[test]
fn non_negative_integers() {
    assert_eq!(non_negative_integer(&mut partial(b"42)")).unwrap(), "42");
    assert_eq!(non_negative_integer(&mut complete(b"42")).unwrap(), "42");
    assert!(incomplete(non_negative_integer(&mut partial(b"42"))));
    assert!(invalid(non_negative_integer(&mut partial(b"-1 "))));
}

#[test]
fn manchester_numbers_by_kind() {
    let cases: [(&[u8], &str, OwlNumberKind); 7] = [
        (b"42 ", "42", OwlNumberKind::Integer),
        (b"-7,", "-7", OwlNumberKind::Integer),
        (b"1.5 ", "1.5", OwlNumberKind::Decimal),
        (b"1.5f ", "1.5", OwlNumberKind::Float),
        (b".5e-3F ", ".5e-3", OwlNumberKind::Float),
        (b"2e5 ", "2", OwlNumberKind::Integer),
        (b"1. ", "1", OwlNumberKind::Integer),
    ];
    for (text, lexical, kind) in cases {
        let number = manchester_number(&mut partial(text)).unwrap();
        assert_eq!(
            (number.lexical(), number.kind()),
            (lexical, kind),
            "{text:?}"
        );
    }
    assert!(incomplete(manchester_number(&mut partial(b"1"))));
    assert!(incomplete(manchester_number(&mut partial(b"1."))));
    assert!(incomplete(manchester_number(&mut partial(b"1e"))));
    assert_eq!(manchester_number(&mut complete(b"1e")).unwrap().text(), "1");
    assert!(invalid(manchester_number(&mut partial(b"x "))));
    assert!(invalid(manchester_number(&mut partial(b"+ "))));
}

#[test]
fn manchester_punctuation_and_facets() {
    let mut input = partial(b"^^<=<>=>(");
    let tokens: Vec<_> = (0..5)
        .map(|_| manchester_punctuation(&mut input).unwrap())
        .collect();
    assert_eq!(
        tokens,
        [
            ManchesterPunctuation::DatatypeMarker,
            ManchesterPunctuation::LessEqual,
            ManchesterPunctuation::Less,
            ManchesterPunctuation::GreaterEqual,
            ManchesterPunctuation::Greater,
        ]
    );
    assert!(incomplete(manchester_punctuation(&mut partial(b"<"))));
    assert_eq!(
        manchester_punctuation(&mut complete(b"<")).unwrap(),
        ManchesterPunctuation::Less
    );
    assert!(invalid(manchester_punctuation(&mut partial(b"^x"))));
    assert!(ManchesterPunctuation::is_delimiter(b'@'));
    assert!(!ManchesterPunctuation::is_delimiter(b':'));
}

#[test]
fn functional_punctuation_tokens() {
    let mut input = partial(b"(=)^^x");
    for expected in [
        FunctionalPunctuation::Open,
        FunctionalPunctuation::Equals,
        FunctionalPunctuation::Close,
        FunctionalPunctuation::DatatypeMarker,
    ] {
        assert_eq!(functional_punctuation(&mut input).unwrap(), expected);
    }
    assert!(incomplete(functional_punctuation(&mut partial(b"^"))));
    assert!(invalid(functional_punctuation(&mut partial(b"x"))));
}

#[test]
fn comments_end_at_a_line_break() {
    let mut input = partial(b"# a comment\nnext");
    assert_eq!(owl_comment(&mut input).unwrap(), " a comment");
    assert_eq!(&*input, b"\nnext");
    assert!(incomplete(owl_comment(&mut partial(b"# open"))));
    assert_eq!(owl_comment(&mut complete(b"# end")).unwrap(), " end");
    assert!(invalid(owl_comment(&mut partial(b"#\xff\n"))));
}
