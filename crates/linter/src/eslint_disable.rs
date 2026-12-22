//! Preprocess `# eslint-disable*` directive comments embedded in `.graphql`
//! source text and produce a `Suppressions` map used to filter diagnostics.
//!
//! Upstream `@graphql-eslint` processes these directives at the `ESLint`
//! framework level, so rules never see the suppressed violations. We replicate
//! that behaviour as a post-processing step applied after rules emit diagnostics
//! — in the production pipeline (`graphql-analysis::lint_integration`) and in
//! the upstream-port test harness — rather than threading suppression state
//! through every rule's `check` signature.
//!
//! Supported directives (matching upstream):
//! - `# eslint-disable-next-line [rule, ...]` — suppresses the following line
//!   and standalone directive comments. Bare form suppresses all rules.
//! - `# eslint-disable [rule, ...]` — suppresses from this line forward until
//!   a matching `eslint-enable` (or end of file). Bare form suppresses all.
//! - `# eslint-enable [rule, ...]` — re-enables rules disabled above.

/// A resolved set of suppressed `(rule_name, line_number)` pairs derived from
/// directive comments in a single source file. Line numbers are 1-based.
pub struct Suppressions {
    /// Ranges of (`start_line`, `end_line`, `rule_or_none`) that are suppressed.
    /// `rule` is `None` for bare directives that suppress every rule.
    ranges: Vec<SuppressionRange>,
}

struct SuppressionRange {
    /// First 1-based line that is suppressed (inclusive).
    start_line: u32,
    /// Last 1-based line that is suppressed (inclusive).
    end_line: u32,
    /// The specific rule suppressed, or `None` for "all rules".
    rule: Option<String>,
}

impl Suppressions {
    /// Parse `source` and build a `Suppressions` map.
    #[must_use]
    pub fn from_source(source: &str) -> Self {
        let mut ranges = Vec::new();

        // Track open `eslint-disable` blocks: rule_or_none → start_line.
        let mut open_blocks: Vec<(Option<String>, u32)> = Vec::new();

        if !source.contains("eslint-") {
            return Self { ranges };
        }

        // Lex the GraphQL so trailing comments count, but examples inside
        // quoted descriptions and block strings cannot disable rules.
        let lines = graphql_syntax::LineIndex::new(source);
        for token in apollo_parser::Lexer::new(source).flatten() {
            if token.kind() != apollo_parser::TokenKind::Comment {
                continue;
            }
            if let Some(directive) = parse_eslint_directive(token.data()) {
                let line_no = lines.line_col(token.index()).0 as u32 + 1;
                match directive.kind {
                    DirectiveKind::DisableNextLine => {
                        // A trailing directive must not silence the preceding code.
                        let trailing = source[..token.index()]
                            .rsplit('\n')
                            .next()
                            .is_some_and(|prefix| !prefix.trim().is_empty());
                        let start_line = line_no + u32::from(trailing);
                        let end_line = line_no + 1;
                        if directive.rules.is_empty() {
                            ranges.push(SuppressionRange {
                                start_line,
                                end_line,
                                rule: None,
                            });
                        } else {
                            for rule in directive.rules {
                                ranges.push(SuppressionRange {
                                    start_line,
                                    end_line,
                                    rule: Some(rule),
                                });
                            }
                        }
                    }
                    DirectiveKind::Disable => {
                        if directive.rules.is_empty() {
                            open_blocks.push((None, line_no));
                        } else {
                            for rule in directive.rules {
                                open_blocks.push((Some(rule), line_no));
                            }
                        }
                    }
                    DirectiveKind::Enable => {
                        if directive.rules.is_empty() {
                            // Re-enable everything: close all open blocks.
                            for (rule_opt, start) in open_blocks.drain(..) {
                                ranges.push(SuppressionRange {
                                    start_line: start,
                                    end_line: line_no,
                                    rule: rule_opt,
                                });
                            }
                        } else {
                            for rule in directive.rules {
                                // Close the most-recent open block for this rule.
                                if let Some(pos) = open_blocks
                                    .iter()
                                    .rposition(|(r, _)| r.as_deref() == Some(&rule))
                                {
                                    let (rule_opt, start) = open_blocks.remove(pos);
                                    ranges.push(SuppressionRange {
                                        start_line: start,
                                        end_line: line_no,
                                        rule: rule_opt,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        // Any unclosed `eslint-disable` blocks extend to the end of the file.
        // Use u32::MAX as a sentinel meaning "no upper bound".
        for (rule_opt, start) in open_blocks {
            ranges.push(SuppressionRange {
                start_line: start,
                end_line: u32::MAX,
                rule: rule_opt,
            });
        }

        Self { ranges }
    }

    /// Returns `true` if `rule_name` at `line` (1-based) is suppressed.
    #[must_use]
    pub fn is_suppressed(&self, rule_name: &str, line: u32) -> bool {
        self.ranges.iter().any(|r| {
            line >= r.start_line
                && line <= r.end_line
                && (r.rule.is_none() || r.rule.as_deref() == Some(rule_name))
        })
    }
}

#[derive(Debug)]
enum DirectiveKind {
    DisableNextLine,
    Disable,
    Enable,
}

struct ParsedDirective {
    kind: DirectiveKind,
    /// Rule names parsed from the comma-separated list. Empty = bare (all rules).
    rules: Vec<String>,
}

fn parse_eslint_directive(comment: &str) -> Option<ParsedDirective> {
    let body = comment.strip_prefix('#')?.trim_start();
    let (keyword, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let kind = match keyword {
        "eslint-disable-next-line" => DirectiveKind::DisableNextLine,
        "eslint-disable" => DirectiveKind::Disable,
        "eslint-enable" => DirectiveKind::Enable,
        _ => return None,
    };

    let names = rest.split_once("--").map_or(rest, |(names, _)| names);
    let rules = names
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(normalize_rule)
        .collect();

    Some(ParsedDirective { kind, rules })
}

fn normalize_rule(rule: &str) -> String {
    let name = rule
        .strip_prefix("@graphql-eslint/")
        .or_else(|| rule.strip_prefix("@graphql-analyzer/"))
        .or_else(|| rule.strip_prefix("graphql-analyzer/"))
        .unwrap_or(rule);
    let mut words = name.split('-');
    let mut result = words.next().unwrap_or_default().to_owned();
    for word in words {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            result.push(first.to_ascii_uppercase());
            result.push_str(chars.as_str());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_disable_next_line_suppresses_all_rules() {
        let src = "# eslint-disable-next-line\ntype Query {\n  foo: String\n}\n";
        let s = Suppressions::from_source(src);
        // The directive is on line 1; next line is 2.
        assert!(s.is_suppressed("no-hashtag-description", 1));
        assert!(s.is_suppressed("no-hashtag-description", 2));
        assert!(s.is_suppressed("anything", 2));
        assert!(!s.is_suppressed("anything", 3));
    }

    #[test]
    fn named_disable_next_line_suppresses_only_named_rule() {
        let src = "type User {\n  # eslint-disable-next-line noTypenamePrefix\n  userId: ID!\n}";
        let s = Suppressions::from_source(src);
        // directive is on line 2, next is line 3
        assert!(s.is_suppressed("noTypenamePrefix", 3));
        assert!(!s.is_suppressed("otherRule", 3));
    }

    #[test]
    fn disable_enable_block() {
        let src = "# eslint-disable myRule\ntype A {}\n# eslint-enable myRule\ntype B {}\n";
        let s = Suppressions::from_source(src);
        assert!(s.is_suppressed("myRule", 2));
        assert!(!s.is_suppressed("myRule", 4));
    }

    #[test]
    fn unclosed_disable_block_extends_to_eof() {
        let src = "# eslint-disable myRule\ntype A {}\n";
        let s = Suppressions::from_source(src);
        assert!(s.is_suppressed("myRule", 2));
        assert!(s.is_suppressed("myRule", 99));
    }

    #[test]
    fn accepts_trailing_scoped_directives_with_reasons() {
        let src = r#""Result" # eslint-disable-next-line @graphql-eslint/strict-id-in-types, @graphql-analyzer/no-unreachable-types -- generated, no id
type Result { name: String }
type Other { name: String }"#;
        let s = Suppressions::from_source(src);
        assert!(s.is_suppressed("strictIdInTypes", 2));
        assert!(s.is_suppressed("noUnreachableTypes", 2));
        assert!(!s.is_suppressed("noTypenamePrefix", 2));
        assert!(!s.is_suppressed("strictIdInTypes", 3));
    }

    #[test]
    fn directives_must_be_graphql_comments() {
        let src = r#""""
# eslint-disable
"""
type Result { name: String }
"#;
        assert!(!Suppressions::from_source(src).is_suppressed("strictIdInTypes", 4));
    }

    #[test]
    fn scopes_are_normalized_when_reenabling_rules() {
        let src = "# eslint-disable @graphql-eslint/no-deprecated -- legacy\nquery A { a }\n# eslint-enable noDeprecated\nquery B { b }";
        let s = Suppressions::from_source(src);
        assert!(s.is_suppressed("noDeprecated", 2));
        assert!(!s.is_suppressed("noDeprecated", 4));
        let other = Suppressions::from_source("# eslint-disable other/no-deprecated");
        assert!(!other.is_suppressed("noDeprecated", 2));
    }

    #[test]
    fn trailing_next_line_directives_do_not_hide_same_line_errors() {
        let src = "query A { old } # eslint-disable-next-line @graphql-eslint/no-deprecated
query B { old }";
        let s = Suppressions::from_source(src);
        assert!(!s.is_suppressed("noDeprecated", 1));
        assert!(s.is_suppressed("noDeprecated", 2));
    }
}
