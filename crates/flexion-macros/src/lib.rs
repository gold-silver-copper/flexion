//! A generated grammar's listed words, written grouped by what they are
//! (`Tag => ["#aak", "#aal"]`), and turned when the crate is built into the
//! one array, sorted by word, the grammar looks words up in:
//! `&[(Cow::Borrowed("#aak"), Tag), (Cow::Borrowed("#aal"), Tag), …]`.
//!
//! ```
//! # use std::borrow::Cow;
//! const LISTED: &[(Cow<'static, str>, u8)] = flexion_macros::listed! {
//!     1 => ["#мама"],
//!     0 => ["#папа", "#дядя"],
//! };
//! assert_eq!(LISTED[0], (Cow::Borrowed("#дядя"), 0));
//! ```
//!
//! A word is a plain string literal with only the escapes the printer
//! writes (`\\`, `\"`, `\n`, `\t`, `\r`, `\u{…}`); anything else is a
//! compile error naming it:
//!
//! ```compile_fail
//! const RAW: &[(std::borrow::Cow<'static, str>, u8)] = flexion_macros::listed! { 0 => [r"#a"] };
//! ```
//!
//! ```compile_fail
//! const HEX: &[(std::borrow::Cow<'static, str>, u8)] = flexion_macros::listed! { 0 => ["#\x41"] };
//! ```

use proc_macro::{Delimiter, Literal, TokenStream, TokenTree};

/// See the crate's documentation.
#[proc_macro]
pub fn listed(input: TokenStream) -> TokenStream {
    match expand(input) {
        Ok(out) => out,
        Err(message) => format!("compile_error!({message:?})")
            .parse()
            .unwrap_or_default(),
    }
}

fn expand(input: TokenStream) -> Result<TokenStream, String> {
    let mut entries: Vec<(String, Literal, TokenTree)> = Vec::new();
    let mut tokens = input.into_iter().peekable();
    while let Some(value) = tokens.next() {
        for want in ['=', '>'] {
            match tokens.next() {
                Some(TokenTree::Punct(p)) if p.as_char() == want => {}
                _ => return Err(format!("listed!: `=>` after {value}")),
            }
        }
        let Some(TokenTree::Group(words)) = tokens.next() else {
            return Err(format!("listed!: `[words]` after {value} =>"));
        };
        if words.delimiter() != Delimiter::Bracket {
            return Err(format!("listed!: `[words]` after {value} =>"));
        }
        for word in words.stream() {
            // A word passed on by another macro comes in a group of its own.
            let word = match word {
                TokenTree::Group(g) if g.delimiter() == Delimiter::None => {
                    let mut inner = g.stream().into_iter();
                    match (inner.next(), inner.next()) {
                        (Some(only), None) => only,
                        _ => return Err(format!("listed!: a word, not {g}")),
                    }
                }
                other => other,
            };
            match word {
                TokenTree::Literal(l) => {
                    let text = unquote(&l.to_string())?;
                    entries.push((text, l, value.clone()));
                }
                TokenTree::Punct(p) if p.as_char() == ',' => {}
                other => return Err(format!("listed!: a word, not {other}")),
            }
        }
        if let Some(TokenTree::Punct(p)) = tokens.peek()
            && p.as_char() == ','
        {
            tokens.next();
        }
    }
    // As the grammar looks them up: by the word's bytes.
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = String::from("&[");
    for (_, literal, value) in &entries {
        out.push_str(&format!(
            "(::std::borrow::Cow::Borrowed({literal}), {value}),"
        ));
    }
    out.push(']');
    out.parse().map_err(|e| format!("listed!: {e:?}"))
}

/// The text of a string literal as the printer writes it (`"a\u{301}"`):
/// plain quotes, and only the escapes `\\`, `\"`, `\n`, `\t`, `\r` and
/// `\u{…}`, with no line break or tab written out (the printer escapes
/// them). Anything else (a raw string, `\x41`, a line continued by `\`)
/// is an error naming the literal. `sound-law-macros` reads its strings
/// the same way.
fn unquote(literal: &str) -> Result<String, String> {
    let inner = literal
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or(format!("listed!: a plain string, not {literal}"))?;
    let bad = || format!("listed!: an escape the printer doesn't write in {literal}");
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if matches!(c, '\n' | '\r' | '\t') {
            return Err(format!(
                "listed!: a line break or tab written out in {literal}: write it as an escape"
            ));
        }
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next() {
            Some('\\') => '\\',
            Some('"') => '"',
            Some('n') => '\n',
            Some('t') => '\t',
            Some('r') => '\r',
            Some('u') if chars.next() == Some('{') => {
                let mut hex = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(h) if h.is_ascii_hexdigit() && hex.len() < 6 => hex.push(h),
                        _ => return Err(bad()),
                    }
                }
                u32::from_str_radix(&hex, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or_else(bad)?
            }
            _ => return Err(bad()),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::unquote;

    #[test]
    fn reads_what_the_printer_writes_and_nothing_else() {
        let printed = r#""a\\b\"c\nd\te\rf\u{301}\u{1F600}""#;
        assert_eq!(
            unquote(printed).as_deref(),
            Ok("a\\b\"c\nd\te\rf\u{301}\u{1F600}")
        );
        for bad in [
            r##"r"a""##,
            r###"r#"a"#"###,
            r#""\x41""#,
            "\"a\\\n b\"",
            r#""\0""#,
            r#""\'""#,
            r#""\u{}""#,
            r#""\u{41""#,
            r#""\u{1234567}""#,
            r#""\u{D800}""#,
            r#"b"a""#,
            "\"a\nb\"",
            "\"a\r\nb\"",
            "\"a\tb\"",
        ] {
            let err = unquote(bad).err();
            assert!(
                err.as_deref().is_some_and(|e| e.contains(bad)),
                "{bad}: {err:?}"
            );
        }
    }
}
