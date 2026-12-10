//! Roff document composer
//!
//! [ROFF] is a family of Unix text-formatting languages, implemented
//! by the `nroff`, `troff`, and `groff` programs, among others. See
//! [groff(7)] for a description of the language. This structure is an
//! abstract representation of a document in ROFF format. It is meant
//! for writing code to generate ROFF documents, such as manual pages.
//!
//!
//! For purposes of generating manpages you can use one of few available macro packages:
//! - [man(7)] — legacy formatting language for manual pages
//! - [mdoc(7)] - semantic markup language for formatting manual pages
//!
//! With more detailed information available <http://mandoc.bsd.lv>
//!
//! [man(7)]: http://mandoc.bsd.lv/man/man.7.html
//! [mdoc(7)]: http://mandoc.bsd.lv/man/mdoc.7.html
//! [groff(7)]: https://manpages.debian.org/bullseye/groff/groff.7.en.html
//! [ROFF]: https://en.wikipedia.org/wiki/Roff_(software)

use super::escape::APOSTROPHE_PREAMBLE;
use super::escape::Escape;
use super::escape::escape;

/// A document under construction
#[derive(Debug, Default)]
pub(super) struct Roff {
  /// Fragments and the way to escape them, in order.
  payload:                   Vec<(Escape, String)>,
  /// keep or strip newlines from inserted text
  ///
  /// newlines can come with a special meaning, for example adding a section header relies on
  /// them, newlines are always stripped from [`control`](Self::control) arguments.
  pub(super) strip_newlines: bool,
}

/// Font selector
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(super) enum Font {
  /// Roman font - regular font that should be used for most of the text
  Roman,

  /// Bold font
  Bold,

  /// Italic font
  Italic,
}

/// Escape code used to return to the previous font
const RESTORE_FONT: &str = "\\fP";

impl Font {
  /// Escape sequence needed to set this font
  const fn escape(self) -> &'static str {
    match self {
      Self::Bold => "\\fB",
      Self::Italic => "\\fI",
      Self::Roman => "\\fR",
    }
  }
}

impl Roff {
  /// Add a fragment
  fn push(&mut self, rule: Escape, text: &str) {
    self.payload.push((rule, text.to_owned()));
  }

  /// Insert a raw control sequence
  ///
  /// `name` should not contain initial `'.'`.
  /// Arguments are escaped accordingly
  pub(super) fn control(&mut self, name: &str, args: &[&str]) {
    self.push(Escape::UnescapedAtNewline, ".");
    self.push(Escape::Unescaped, name);
    for arg in args {
      self.push(Escape::Unescaped, " ");
      // empty macro argument can be specified as "", mostly useful for TH macro
      // which takes several arguments positionally
      self.push(Escape::Spaces, if arg.is_empty() { "\"\"" } else { arg });
    }
    self.linebreak();
  }

  /// Insert a line break in the Roff document source
  ///
  /// This will not show up in the output of the roff program.
  pub(super) fn linebreak(&mut self) {
    self.push(Escape::UnescapedAtNewline, "");
  }

  /// Insert a plain text string, special characters are escaped
  fn plaintext(&mut self, text: &str) {
    let rule = if self.strip_newlines {
      Escape::SpecialNoNewline
    } else {
      Escape::Special
    };
    self.push(rule, text);
  }

  /// Insert one or more string slices using custom font for each one
  pub(super) fn text(&mut self, fragments: &[(Font, &str)]) {
    let mut previous = None;
    for &(font, text) in fragments {
      if previous != Some(font) {
        self.push(Escape::Unescaped, font.escape());
        previous = Some(font);
      }
      self.plaintext(text);
    }
    if previous.is_some() {
      self.push(Escape::Unescaped, RESTORE_FONT);
    }
  }

  /// Render Roff document to `String`
  ///
  /// This method creates a valid ROFF document which can be fed to a ROFF implementation
  pub(super) fn render(&self) -> String {
    [APOSTROPHE_PREAMBLE, &escape(&self.payload)].concat()
  }
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Font;
  use super::Roff;
  use super::escape;

  /// Outcome of rendering a document.
  type RoffCheck = Result<(), ComparisonFailure<String, &'static str>>;

  /// Require a document to render as `expected`, not counting the preamble.
  fn ensure_body(write: impl FnOnce(&mut Roff), expected: &'static str) -> RoffCheck {
    let mut roff = Roff::default();
    write(&mut roff);
    ensure_eq(escape(&roff.payload), expected, "the document renders as expected").map(drop)
  }

  #[test]
  fn escape_dash_in_plaintext() -> RoffCheck {
    ensure_body(|roff| roff.plaintext("-"), r"\-")
  }

  #[test]
  fn escape_backslash_in_plaintext() -> RoffCheck {
    ensure_body(|roff| roff.plaintext(r"\x"), r"\\x")
  }

  #[test]
  fn escape_backslash_and_dash_in_plaintext() -> RoffCheck {
    ensure_body(|roff| roff.plaintext(r"\-"), r"\\\-")
  }

  #[test]
  fn escapes_leading_control_chars_and_space_in_plaintext() -> RoffCheck {
    ensure_body(|roff| roff.plaintext("foo\n.bar\n'yo\n hmm"), "foo\n\\&.bar\n\\&\\*(Aqyo\n hmm")
  }

  #[test]
  fn escape_plain_in_plaintext() -> RoffCheck {
    ensure_body(|roff| roff.plaintext("abc"), "abc")
  }

  #[test]
  fn render_dash_in_plaintext() -> RoffCheck {
    ensure_body(|roff| roff.plaintext("foo-bar"), "foo\\-bar")
  }

  #[test]
  fn strips_newlines_from_plaintext() -> RoffCheck {
    ensure_body(
      |roff| {
        roff.strip_newlines = true;
        roff.plaintext("foo\n.bar");
      },
      "foo .bar",
    )
  }

  #[test]
  fn render_dash_in_font() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Roman, "foo-bar")]), "\\fRfoo\\-bar\\fP")
  }

  #[test]
  fn render_roman() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Roman, "foo")]), "\\fRfoo\\fP")
  }

  #[test]
  fn render_italic() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Italic, "foo")]), "\\fIfoo\\fP")
  }

  #[test]
  fn render_bold() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Bold, "foo")]), "\\fBfoo\\fP")
  }

  #[test]
  fn render_text_roman() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Roman, "roman")]), "\\fRroman\\fP")
  }

  #[test]
  fn render_text_with_leading_period() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Roman, ".roman")]), "\\fR.roman\\fP")
  }

  #[test]
  fn render_text_with_newline_period() -> RoffCheck {
    ensure_body(|roff| roff.text(&[(Font::Roman, "foo\n.roman")]), "\\fRfoo\n\\&.roman\\fP")
  }

  #[test]
  fn render_line_break() -> RoffCheck {
    ensure_body(
      |roff| {
        roff.text(&[(Font::Roman, "roman\n")]);
        roff.control("br", &[]);
        roff.text(&[(Font::Roman, "more\n")]);
      },
      "\\fRroman\n\\fP\n.br\n\\fRmore\n\\fP",
    )
  }

  #[test]
  fn render_control() -> RoffCheck {
    ensure_body(
      |roff| roff.control("foo", &["bar", "foo and bar", ""]),
      ".foo bar foo\\ and\\ bar \"\"\n",
    )
  }

  #[test]
  fn twice_bold() -> RoffCheck {
    ensure_body(
      |roff| {
        roff.text(&[
          (Font::Bold, "bold,"),
          (Font::Roman, " more bold"),
          (Font::Bold, " and more bold"),
        ]);
      },
      "\\fBbold,\\fR more bold\\fB and more bold\\fP",
    )
  }

  #[test]
  fn multiple_controls() -> RoffCheck {
    ensure_body(
      |roff| {
        roff.control("br", &[]);
        roff.control("br", &[]);
        roff.control("br", &[]);
      },
      ".br\n.br\n.br\n",
    )
  }
}
