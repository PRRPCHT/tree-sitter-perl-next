//! Perl language support for the [tree-sitter](https://tree-sitter.github.io/) parsing library.

use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn tree_sitter_perl() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for the Perl grammar.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_perl) };

/// The content of the [`node-types.json`] file for the Perl grammar.
pub const NODE_TYPES: &str = include_str!("node-types.json");

/// The syntax highlighting query for the Perl grammar.
pub const HIGHLIGHTS_QUERY: &str = include_str!("../queries/highlights.scm");

/// The injections query for Perl.
pub const INJECTIONS_QUERY: &str = include_str!("../queries/injections.scm");

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Perl parser");
    }

    #[test]
    fn test_can_parse_perl() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Perl parser");

        let code = r#"
#!/usr/bin/perl
use strict;
use warnings;

my $name = "World";
my @items = (1, 2, 3);
my %lookup = (a => 1, b => 2);

sub greet {
    my ($who) = @_;
    print "Hello, $who!\n";
}

greet($name);

for my $item (@items) {
    print "$item\n";
}
"#;

        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();
        assert!(
            !root.has_error(),
            "Parse tree has errors: {}",
            root.to_sexp()
        );
    }

    #[test]
    fn test_highlights_query_is_valid() {
        let language: tree_sitter::Language = super::LANGUAGE.into();
        tree_sitter::Query::new(&language, super::HIGHLIGHTS_QUERY)
            .expect("HIGHLIGHTS_QUERY should be a valid query for the Perl grammar");
    }

    #[test]
    fn test_highlights_query_matches_perl_nodes() {
        use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator as _};

        let language: tree_sitter::Language = super::LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language).unwrap();

        let code = r#"my $x = "hello";"#;
        let tree = parser.parse(code, None).unwrap();

        let query = Query::new(&language, super::HIGHLIGHTS_QUERY).unwrap();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, tree.root_node(), code.as_bytes());

        let mut capture_names: Vec<String> = vec![];
        while let Some(m) = matches.next() {
            for cap in m.captures {
                let name = query.capture_names()[cap.index as usize].to_string();
                if !capture_names.contains(&name) {
                    capture_names.push(name);
                }
            }
        }

        assert!(
            capture_names.contains(&"keyword".to_string()),
            "should match 'my' as @keyword"
        );
        assert!(
            capture_names.contains(&"variable".to_string()),
            "should match $x as @variable"
        );
        assert!(
            capture_names.contains(&"string".to_string()),
            "should match string literal as @string"
        );
    }

    #[test]
    fn test_injections_query_is_valid() {
        let language: tree_sitter::Language = super::LANGUAGE.into();
        tree_sitter::Query::new(&language, super::INJECTIONS_QUERY)
            .expect("INJECTIONS_QUERY should be a valid query for the Perl grammar");
    }

    #[test]
    fn test_injections_query_matches_substitution_with_e_modifier() {
        use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator as _};

        let language: tree_sitter::Language = super::LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language).unwrap();

        let code = r#"$x =~ s/foo/uc($1)/e;"#;
        let tree = parser.parse(code, None).unwrap();

        let query = Query::new(&language, super::INJECTIONS_QUERY).unwrap();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, tree.root_node(), code.as_bytes());

        let mut found_perl_injection = false;
        while let Some(m) = matches.next() {
            for prop in query.property_settings(m.pattern_index) {
                if prop.key.as_ref() == "injection.language"
                    && let Some(val) = &prop.value
                    && val.as_ref() == "perl"
                {
                    found_perl_injection = true;
                }
            }
        }

        assert!(
            found_perl_injection,
            "should inject Perl for s///e replacement"
        );
    }
}
