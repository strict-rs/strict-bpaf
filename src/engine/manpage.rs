//! Manual page renderer.

use super::buffer::Block;
use super::buffer::Doc;
use super::buffer::Style;
use super::buffer::Token;
use super::roff::Font;
use super::roff::Roff;

/// Manual page section
#[derive(Debug, Clone, Copy)]
pub enum Section<'a> {
  /// General commands
  General,
  /// System calls
  SystemCall,
  /// Library functions such as C standard library functions
  LibraryFunction,
  /// Special files (usually devices in /dev) and drivers
  SpecialFile,
  /// File formats and conventions
  FileFormat,
  /// Games and screensavers
  Game,
  /// Miscellaneous
  Misc,
  /// System administration commands and daemons
  Sysadmin,
  /// Custom section
  Custom(&'a str),
}

impl<'a> Section<'a> {
  /// Name of the section in the header of the page
  pub(super) const fn as_str(self) -> &'a str {
    match self {
      Self::General => "1",
      Self::SystemCall => "2",
      Self::LibraryFunction => "3",
      Self::SpecialFile => "4",
      Self::FileFormat => "5",
      Self::Game => "6",
      Self::Misc => "7",
      Self::Sysadmin => "8",
      Self::Custom(name) => name,
    }
  }
}

impl From<Style> for Font {
  fn from(style: Style) -> Self {
    match style {
      Style::Text => Self::Roman,
      Style::Emphasis | Style::Literal => Self::Bold,
      Style::Metavar | Style::Invalid => Self::Italic,
    }
  }
}

/// Render a document as a manual page, `title` contains arguments for `TH` macro
#[allow(
  clippy::single_call_fn,
  reason = "the page header and the body go through the same roff document, whose type stays private to this renderer"
)]
pub(super) fn manpage(doc: &Doc, title: &[&str]) -> String {
  let mut page = Manpage::default();
  page.roff.control("TH", title);
  for token in &doc.tokens {
    match *token {
      Token::Text(ref text, style) => page.text(text, style),
      Token::BlockStart(block) => page.start(block),
      Token::BlockEnd(block) => page.end(block),
    }
  }
  page.roff.render()
}

/// State of the manual page renderer
#[derive(Debug, Default)]
struct Manpage {
  /// Page under construction.
  roff:   Roff,
  /// sections and subsections are implemented with .SH and .SS
  /// control messages and it is easier to provide them right away
  /// We also strip styling from them and change sections to all caps
  header: Option<String>,
}

impl Manpage {
  /// Render a text fragment
  fn text(&mut self, text: &str, style: Style) {
    if let Some(ref mut header) = self.header {
      header.push_str(text);
      return;
    }
    if style == Style::Emphasis {
      self.roff.control("SS", &[]);
    }
    self.roff.text(&[(Font::from(style), text)]);
  }

  /// Render captured header
  fn finish_header(&mut self, macro_name: &str) {
    let header = self.header.take().unwrap_or_default();
    self.roff.control(macro_name, &[&header.to_uppercase()]);
  }

  /// Enter a block
  fn start(&mut self, block: Block) {
    match block {
      Block::Header | Block::Section2 | Block::Section3 | Block::Section4 => {
        self.header = Some(self.header.take().unwrap_or_default());
      }
      Block::ItemTerm => {
        self.roff.control("TP", &[]);
        self.roff.strip_newlines = true;
      }
      Block::Mono | Block::ItemBody | Block::DefinitionList | Block::Inline => {}
      Block::Paragraph => self.roff.control("PP", &[]),
      Block::Meta => self.roff.control("nf", &[]),
      Block::TermRef => self.roff.text(&[(Font::Roman, "`")]),
    }
  }

  /// Leave a block
  fn end(&mut self, block: Block) {
    match block {
      Block::Header => self.finish_header("SH"),
      Block::Section2 | Block::Section3 | Block::Section4 => self.finish_header("SS"),
      Block::ItemTerm => {
        self.roff.linebreak();
        self.roff.strip_newlines = false;
      }
      Block::ItemBody => {
        self.roff.control("PP", &[]);
        self.roff.strip_newlines = false;
      }
      Block::Mono | Block::DefinitionList | Block::Paragraph | Block::Inline => {}
      Block::Meta => self.roff.control("fi", &[]),
      Block::TermRef => self.roff.text(&[(Font::Roman, "`")]),
    }
  }
}
