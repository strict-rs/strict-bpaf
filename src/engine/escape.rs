//! Escape and concatenate strings according to Roff escape rules

/// Replacement for apostrophes
///
/// <https://bugs.debian.org/cgi-bin/bugreport.cgi?bug=507673#65>
const APOSTROPHE: &str = "\\*(Aq";

/// A preamble added to the start of rendered output.
///
/// This defines a string variable that contains an apostrophe. For
/// historical reasons, there seems to be no other portable way to
/// represent apostrophes across various implementations of the ROFF
/// language. In implementations that produce output like `PostScript`
/// or PDF, an apostrophe gets typeset as a right single quote, which
/// looks different from an apostrophe. For terminal output ("ASCII"),
/// such as when using nroff, an apostrophe looks indistinguishable
/// from a right single quote. For manual pages, and similar content,
/// an apostrophe is more generally desired than the right single
/// quote, so we convert all apostrophe characters in input text into
/// a use of the string variable defined in the preamble.
///
/// See: <https://bugs.debian.org/cgi-bin/bugreport.cgi?bug=507673#65>
pub(super) const APOSTROPHE_PREAMBLE: &str = ".ie \\n(.g .ds Aq \\(aq\n.el .ds Aq '\n";

/// Escaping rules
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(super) enum Escape {
  /// Insert a newline character unless on a new line already
  UnescapedAtNewline,

  /// Escape space characters (`' '`) and newlines (`'\n'`)
  /// This escape is used for control sequence arguments
  Spaces,

  /// Escape characters roff considers special:
  /// - `'.'` and `'\''` at the beginning of the line,
  /// - `'-'` and `'\\'` when inside the body
  /// - replace `'\''` with [`APOSTROPHE`]
  Special,

  /// Similar to [`Special`](Escape::Special) but also replaces `'\n'` with `' '`
  SpecialNoNewline,

  /// Input is written as is
  Unescaped,
}

/// Escape a sequence of strings according to escaping rules
#[allow(
  clippy::single_call_fn,
  reason = "escaping works on a list of fragments and is tested without composing a document"
)]
pub(super) fn escape(fragments: &[(Escape, String)]) -> String {
  let mut out = String::new();
  let mut at_line_start = true;
  for &(rule, ref payload) in fragments {
    if !at_line_start && rule == Escape::UnescapedAtNewline {
      out.push('\n');
      at_line_start = true;
    }
    for letter in payload.chars() {
      match (rule, letter) {
        (Escape::Spaces, ' ' | '\n') => out.push_str("\\ "),
        (Escape::SpecialNoNewline, '\n') => out.push(' '),
        (Escape::Special | Escape::SpecialNoNewline, _) => special(&mut out, letter, at_line_start),
        (Escape::Spaces | Escape::Unescaped | Escape::UnescapedAtNewline, _) => out.push(letter),
      }
      at_line_start = letter == '\n' && rule != Escape::SpecialNoNewline;
    }
  }
  out
}

/// Escape a character roff can consider special
#[allow(
  clippy::single_call_fn,
  reason = "the prefix, the replacement and the plain character are independent decisions that don't fit the table of rules"
)]
fn special(out: &mut String, letter: char, at_line_start: bool) {
  if at_line_start && (letter == '.' || letter == '\'') {
    out.push_str("\\&");
  }
  match letter {
    '\\' | '-' => {
      out.push('\\');
      out.push(letter);
    }
    '\'' => out.push_str(APOSTROPHE),
    _ => out.push(letter),
  }
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Escape;
  use super::escape;

  #[test]
  fn sample() -> Result<(), ComparisonFailure<String, &'static str>> {
    let fragments = [
      (Escape::Unescaped, "\\fI".to_owned()),
      (Escape::Special, "test".to_owned()),
      (Escape::Unescaped, "\\fP".to_owned()),
    ];
    ensure_eq(escape(&fragments), "\\fItest\\fP", "escape sequences are kept as is").map(drop)
  }
}
