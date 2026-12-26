//! Text with semantic styles and its renderers.

use std::fmt;

use super::color::Color;
use super::console::Console;
use super::console::MAX_WIDTH;
use super::html::Html;
use super::html::Markdown;
use super::item::Item;
use super::meta::Meta;
use super::meta_help::Metavar;

impl From<&[(&str, Style)]> for Doc {
  fn from(fragments: &[(&str, Style)]) -> Self {
    let mut doc = Self::default();
    for &(text, style) in fragments {
      doc.write_str(text, style);
    }
    doc
  }
}

impl<const N: usize> From<&'static [(&'static str, Style); N]> for Doc {
  fn from(fragments: &'static [(&'static str, Style); N]) -> Self {
    Self::from(fragments.as_slice())
  }
}

impl From<&str> for Doc {
  fn from(text: &str) -> Self {
    let mut doc = Self::default();
    doc.text(text);
    doc
  }
}

/// Parser metainformation
///
/// This is a newtype around internal parser metainfo representation, generated
/// with [`Parser::with_group_help`](crate::Parser::with_group_help) and consumed by
/// [`Doc::meta`]
#[derive(Debug, Copy, Clone)]
pub struct MetaInfo<'a>(pub(super) &'a Meta);

/// Style of a text fragment inside of [`Doc`]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum Style {
  /// Plain text, no decorations
  Text,

  /// Word with emphasis - things like "Usage", "Available options", etc
  Emphasis,

  /// Something user needs to type literally - command names, etc
  Literal,

  /// Metavavar placeholder - something user needs to replace with own input
  Metavar,

  /// Invalid input given by user - used to display invalid parts of the input
  Invalid,
}

/// Semantic block of a document
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(super) enum Block {
  /// level 1 section header, block for separate command inside manpage, not used in --help
  #[cfg(feature = "docgen")]
  Header,

  /// level 2 section header, "Available options" and such
  Section2,

  // 2 margin
  /// level 3 section header, `group_help` header, etc.
  Section3,

  // 2 margin
  /// Same as level 3, but with no `###` in markdown
  Section4,

  // inline, 4 margin, no nesting
  /// -h, --help
  ItemTerm,

  // widest term up below 20 margin margin plus two, but at least 4.
  /// print usage information, but also items inside Numbered/Unnumbered lists
  ItemBody,

  // 0 margin
  /// Definition list,
  DefinitionList,

  /// block of text, blocks are separated by a blank line in man or help
  /// can contain headers or other items inside
  Paragraph,

  /// inserted when block is written into a block. single blank line in the input
  /// fast forward until the end of current inline block
  Inline,

  // inline
  /// displayed with ticks around it in monochrome or without them when rendered with colors.
  /// In markdown this becomes a link to a term if one is defined
  TermRef,

  /// Surrounds metavars block in manpage
  ///
  /// used only inside `render_manpage` at the moment
  #[cfg(feature = "docgen")]
  Meta,

  /// Monospaced font that goes around parser metainformation
  Mono,
}

/// Smallest part of a document
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum Token {
  /// Styled text.
  Text(String, Style),
  /// Beginning of a block.
  BlockStart(Block),
  /// End of a block.
  BlockEnd(Block),
}

/// String with styled segments.
///
/// You can add style information to generated documentation and help messages
/// For simpliest possible results you can also pass a string slice in all the places
/// that require `impl Into<Doc>`
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Doc {
  /// Text and blocks, in order.
  pub(super) tokens: Vec<Token>,
}

impl fmt::Display for Doc {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let width = f.width().unwrap_or(MAX_WIDTH);
    f.write_str(&self.render_console(true, Color::Monochrome, width))
  }
}

/// Tracks text that is left out of a short help message, up to the end of the current inline block
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Skip(usize);

impl Skip {
  /// Is the current text left out?
  pub(super) const fn enabled(self) -> bool {
    self.0 > 0
  }

  /// Leave out everything up to the end of the current inline block.
  pub(super) const fn enable(&mut self) {
    self.0 = 1;
  }

  /// Enter an inline block.
  pub(super) const fn push(&mut self) {
    if self.0 > 0 {
      self.0 = self.0.saturating_add(1);
    }
  }

  /// Leave an inline block.
  pub(super) const fn pop(&mut self) {
    self.0 = self.0.saturating_sub(1);
  }
}

impl Doc {
  /// Append a fragment of plain text to [`Doc`]
  ///
  /// See [`Doc`] for usage examples
  #[inline]
  pub fn text(&mut self, text: &str) {
    self.write_str(text, Style::Text);
  }

  /// Append a fragment of literal text to [`Doc`]
  ///
  /// See [`Doc`] for usage examples
  #[inline]
  pub fn literal(&mut self, text: &str) {
    self.write_str(text, Style::Literal);
  }

  /// Append a fragment of text with emphasis to [`Doc`]
  ///
  /// See [`Doc`] for usage examples
  #[inline]
  pub fn emphasis(&mut self, text: &str) {
    self.write_str(text, Style::Emphasis);
  }

  /// Append a fragment of unexpected user input to [`Doc`]
  ///
  /// See [`Doc`] for usage examples
  #[inline]
  pub fn invalid(&mut self, text: &str) {
    self.write_str(text, Style::Invalid);
  }

  /// Append a fragment of parser metadata to [`Doc`]
  ///
  /// See [`Doc`] for usage examples
  pub fn meta(&mut self, meta: MetaInfo<'_>, for_usage: bool) {
    self.write_meta(meta.0, for_usage);
  }

  /// Append a `Doc` to [`Doc`]
  ///
  /// See [`Doc`] for usage examples
  pub fn doc(&mut self, buf: &Self) {
    self.block(Block::Inline, |inner| inner.tokens.extend_from_slice(&buf.tokens));
  }

  /// Append a `Doc` to [`Doc`] for plaintext documents try to format
  /// first line as a help section header
  pub fn em_doc(&mut self, buf: &Self) {
    self.block(Block::Inline, |inner| {
      let Some((&Token::Text(ref prefix, Style::Text), rest)) = buf.tokens.split_first() else {
        inner.tokens.extend_from_slice(&buf.tokens);
        return;
      };
      let Some((header, body)) = prefix.split_once('\n') else {
        inner.emphasis(prefix);
        return;
      };
      inner.emphasis(header);
      inner.block(Block::Section3, |section| {
        section.text(body);
        section.tokens.extend_from_slice(rest);
      });
    });
  }

  /// Render a monochrome version of the document
  ///
  /// `full` indicates if full message should be rendered, this makes
  /// difference for rendered help message, otherwise you can pass `true`.
  #[must_use]
  pub fn monochrome(&self, full: bool) -> String {
    self.render_console(full, Color::Monochrome, MAX_WIDTH)
  }

  /// Render doc into html page, used by documentation sample generator
  #[doc(hidden)]
  #[must_use]
  pub fn render_html(&self, full: bool, include_css: bool) -> String {
    let mut html = Html::default();
    html.render(&self.tokens, full);
    html.finish(include_css)
  }

  /// Render doc into markdown document, used by documentation sample generator
  #[must_use]
  pub fn render_markdown(&self, full: bool) -> String {
    let mut markdown = Markdown::default();
    markdown.render(&self.tokens, full);
    markdown.finish()
  }

  /// Render the document for a terminal
  pub(super) fn render_console(&self, full: bool, color: Color, max_width: usize) -> String {
    let mut console = Console::new(full, color, max_width);
    console.render(&self.tokens);
    console.finish()
  }

  /// Is there anything in the document?
  pub(super) const fn is_empty(&self) -> bool {
    self.tokens.is_empty()
  }

  /// Text up to the first newline or the first block, `None` for an empty document
  #[allow(
    clippy::single_call_fn,
    reason = "commands borrow the first line of a description, completion takes it through `to_completion`"
  )]
  pub(super) fn first_line(&self) -> Option<Self> {
    if self.is_empty() {
      return None;
    }
    let mut line = Self::default();
    for token in &self.tokens {
      let Token::Text(ref text, style) = *token else {
        break;
      };
      if let Some((first, _rest)) = text.split_once('\n') {
        line.write_str(first, style);
        break;
      }
      line.write_str(text, style);
    }
    Some(line)
  }

  /// First line as a description for shell completion
  #[cfg(feature = "autocomplete")]
  #[allow(
    clippy::single_call_fn,
    reason = "shells get plain text without a trailing newline, for group titles as well as for help messages"
  )]
  pub(super) fn to_completion(&self) -> Option<String> {
    let line = self.first_line()?.render_console(false, Color::Monochrome, usize::MAX);
    Some(line.trim_end().to_owned())
  }

  /// Surround everything `write` adds with a block
  pub(super) fn block(&mut self, block: Block, write: impl FnOnce(&mut Self)) {
    self.tokens.push(Token::BlockStart(block));
    write(self);
    self.tokens.push(Token::BlockEnd(block));
  }

  /// Refer to something user can type on a command line
  pub(super) fn term(&mut self, write: impl FnOnce(&mut Self)) {
    self.block(Block::TermRef, write);
  }

  /// Append styled text, text is unified with previous text of the same style
  /// [metavar]"foo" + [metavar]"bar" => [metavar]"foobar"
  pub(super) fn write_str(&mut self, input: &str, style: Style) {
    if let Some(&mut Token::Text(ref mut text, previous)) = self.tokens.last_mut()
      && previous == style
    {
      text.push_str(input);
    } else {
      self.tokens.push(Token::Text(input.to_owned(), style));
    }
  }

  /// Append a single styled character
  pub(super) fn write_char(&mut self, letter: char, style: Style) {
    self.write_str(letter.encode_utf8(&mut [0; 4]), style);
  }

  /// Append a placeholder, everything but the conventional uppercase ones goes inside of `<>`
  pub(super) fn metavar(&mut self, metavar: Metavar) {
    let conventional = |letter: char| letter.is_uppercase() || letter.is_ascii_digit() || letter == '-' || letter == '_';
    if metavar.0.chars().all(conventional) {
      self.write_str(metavar.0, Style::Metavar);
    } else {
      self.write_char('<', Style::Metavar);
      self.write_str(metavar.0, Style::Metavar);
      self.write_char('>', Style::Metavar);
    }
  }

  /// Append a command name along with the names of commands it belongs to
  pub(super) fn write_path(&mut self, path: &[String]) {
    for name in path {
      self.literal(name);
      self.text(" ");
    }
  }

  /// Append an item the way it looks in a usage line
  pub(super) fn write_item(&mut self, primitive: &Item) {
    match *primitive {
      Item::Positional {
        metavar, ..
      } => self.metavar(metavar),
      Item::Command {
        ..
      } => self.write_str("COMMAND ...", Style::Metavar),
      Item::Flag {
        name, ..
      } => self.literal(&name.to_string()),
      Item::Argument {
        name,
        metavar,
        ..
      } => {
        self.literal(&name.to_string());
        self.text("=");
        self.metavar(metavar);
      }
      Item::Any {
        ref metavar, ..
      } => self.doc(metavar),
    }
  }

  /// Append a usage line for parser metainformation
  pub(super) fn write_meta(&mut self, meta: &Meta, for_usage: bool) {
    self.block(Block::Mono, |inner| inner.write_normalized(&meta.normalized(for_usage)));
  }

  /// Append already normalized metainformation
  fn write_normalized(&mut self, meta: &Meta) {
    match *meta {
      Meta::And(ref metas) => self.write_separated(metas, " "),
      Meta::Or(ref metas) => self.write_separated(metas, " | "),
      Meta::Optional(ref inner) => {
        self.text("[");
        self.write_normalized(inner);
        self.text("]");
      }
      Meta::Required(ref inner) => {
        self.text("(");
        self.write_normalized(inner);
        self.text(")");
      }
      Meta::Item(ref primitive) => self.write_item(primitive),
      Meta::Many(ref inner) => {
        self.write_normalized(inner);
        self.text("...");
      }
      Meta::Adjacent(ref inner) | Meta::Subsection(ref inner, _) | Meta::Suffix(ref inner, _) => self.write_normalized(inner),
      Meta::Skip => {}
      Meta::CustomUsage(_, ref usage) => self.doc(usage),
      Meta::Strict(ref inner) => {
        self.literal("--");
        self.text(" ");
        self.write_normalized(inner);
      }
    }
  }

  /// Append several normalized metas with something in between
  fn write_separated(&mut self, metas: &[Meta], separator: &str) {
    for (ix, meta) in metas.iter().enumerate() {
      if ix != 0 {
        self.text(separator);
      }
      self.write_normalized(meta);
    }
  }
}
