//! Lexical productions of the OWL 2 Functional-Style Syntax and the OWL 2
//! Manchester Syntax.
//!
//! ```text
//! fullIRI          ::= '<' IRI '>'                       (RFC 3987, absolute)
//! abbreviatedIRI   ::= PNAME_LN                          (SPARQL 1.0)
//! prefixName       ::= PNAME_NS                          (SPARQL 1.0)
//! simpleIRI        ::= PN_LOCAL                          (Manchester, SPARQL 1.0)
//! quotedString     ::= '"' ( [^"\\] | '\"' | '\\' )* '"'
//! nonNegativeInteger ::= [0-9]+
//! integerLiteral   ::= ['+' | '-'] digits                (Manchester)
//! decimalLiteral   ::= ['+' | '-'] digits '.' digits     (Manchester)
//! floatingPointLiteral ::= ['+' | '-'] ( digits ['.' digits] [exponent]
//!                        | '.' digits [exponent] ) ( 'f' | 'F' )
//! exponent         ::= ( 'e' | 'E' ) ['+' | '-'] digits
//! ```
//!
//! Names are scanned by [`iri_namespace::NameProduction`] and full IRIs are
//! validated by [`iri_rfc3987::Iri`], each in the pass that finds the
//! token's end. Every production keeps the crate contract: `Incomplete` on
//! partial input that ends inside the token, `Backtrack` on invalid input.
//! Language tags use [`crate::lang_tag`].

mod comment;
mod full_iri;
mod functional;
mod integer;
mod manchester;
mod name;
mod number;
mod quoted;
mod window;

#[cfg(test)]
mod tests;

pub use comment::owl_comment;
pub use full_iri::full_iri;
pub use functional::{FunctionalPunctuation, functional_punctuation};
pub use integer::non_negative_integer;
pub use manchester::{ManchesterPunctuation, manchester_punctuation};
pub use name::{OwlName, PrefixedName, owl_name, sparql_prefixed_name};
pub use number::{OwlNumber, OwlNumberKind, manchester_number};
pub use quoted::{QuotedString, quoted_string};
