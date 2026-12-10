//! Html and markdown renderers.

use super::buffer::Block;
use super::buffer::Skip;
use super::buffer::Style;
use super::buffer::Token;
use super::splitter::Chunk;
use super::splitter::split;

/// Combination of fonts that stands for a [`Style`]
#[derive(Debug, Copy, Clone, Default)]
enum Font {
  /// Regular text.
  #[default]
  Plain,
  /// Bold monospaced text.
  Literal,
  /// Italic monospaced text.
  Metavar,
  /// Bold text.
  Strong,
}

impl From<Style> for Font {
  fn from(style: Style) -> Self {
    match style {
      Style::Text => Self::Plain,
      Style::Literal => Self::Literal,
      Style::Metavar => Self::Metavar,
      Style::Emphasis | Style::Invalid => Self::Strong,
    }
  }
}

impl Font {
  /// Html tags that start and end the font
  const fn html(self) -> (&'static str, &'static str) {
    match self {
      Self::Plain => ("", ""),
      Self::Literal => ("<tt><b>", "</b></tt>"),
      Self::Metavar => ("<tt><i>", "</i></tt>"),
      Self::Strong => ("<b>", "</b>"),
    }
  }

  /// Markdown delimiters that start and end the font
  const fn markdown(self) -> (&'static str, &'static str) {
    match self {
      Self::Plain => ("", ""),
      Self::Literal => ("**`", "`**"),
      Self::Metavar => ("_`", "`_"),
      Self::Strong => ("**", "**"),
    }
  }
}

/// Style sheet for pages that don't bring their own.
const CSS: &str = "
<style>
div.bpaf-doc {
    padding: 14px;
    background-color:var(--code-block-background-color);
    font-family: \"Source Code Pro\", monospace;
    margin-bottom: 0.75em;
}
div.bpaf-doc dt { margin-left: 1em; }
div.bpaf-doc dd { margin-left: 3em; }
div.bpaf-doc dl { margin-top: 0; padding-left: 1em; }
div.bpaf-doc  { padding-left: 1em; }
</style>";

/// State of the html renderer
#[derive(Debug, Default)]
pub(super) struct Html {
  /// Rendered text.
  out:   String,
  /// Current font.
  font:  Font,
  /// skip tracks text paragraphs, paragraphs starting from the section
  /// one are only shown when full is set to true
  skip:  Skip,
  /// stack keeps track of the AST tree, mostly to be able to tell
  /// if we are rendering definition list or item list
  stack: Vec<Block>,
}

impl Html {
  /// Render all the tokens
  pub(super) fn render(&mut self, tokens: &[Token], full: bool) {
    for token in tokens {
      match *token {
        Token::Text(ref text, style) => self.text(text, style, full),
        Token::BlockStart(block) => self.start(block),
        Token::BlockEnd(block) => self.end(block),
      }
    }
  }

  /// Get the rendered page
  pub(super) fn finish(mut self, include_css: bool) -> String {
    self.set_font(Font::Plain);
    if include_css {
      self.out.push_str(CSS);
    }
    self.out
  }

  /// Switch to a different font
  fn set_font(&mut self, font: Font) {
    self.out.push_str(self.font.html().1);
    self.out.push_str(font.html().0);
    self.font = font;
  }

  /// Make it so new text is separated by an empty line
  #[cfg(feature = "docgen")]
  fn blank_line(&mut self) {
    if !(self.out.is_empty() || self.out.ends_with("<br>\n")) {
      self.out.push_str("<br>\n");
    }
  }

  /// Render a text fragment
  fn text(&mut self, input: &str, style: Style, full: bool) {
    if self.skip.enabled() {
      return;
    }
    self.set_font(Font::from(style));
    for chunk in split(input) {
      match chunk {
        Chunk::Raw(text, _) | Chunk::Code(text) => self.escaped(text),
        #[cfg(feature = "docgen")]
        Chunk::TickedCode(text) => self.escaped(text),
        Chunk::Paragraph if !full => {
          self.skip.enable();
          return;
        }
        Chunk::Paragraph | Chunk::LineBreak => self.out.push_str("<br>\n"),
      }
    }
  }

  /// Render text that can contain html
  fn escaped(&mut self, text: &str) {
    self.out.push_str(&text.replace('<', "&lt;").replace('>', "&gt;"));
  }

  /// Is the current block an element of a definition list, as opposed to a regular one?
  fn in_definition_list(&self) -> bool {
    self.stack.last() == Some(&Block::DefinitionList)
  }

  /// Enter a block
  fn start(&mut self, block: Block) {
    self.set_font(Font::Plain);
    match block {
      #[cfg(feature = "docgen")]
      Block::Header => {
        self.blank_line();
        self.out.push_str("# ");
      }
      Block::Section2 => self.out.push_str("<div>\n"),
      Block::ItemTerm => self.out.push_str("<dt>"),
      Block::ItemBody if self.in_definition_list() => self.out.push_str("<dd>"),
      Block::ItemBody => self.out.push_str("<li>"),
      Block::DefinitionList => self.out.push_str("<dl>"),
      Block::Paragraph => self.out.push_str("<p>"),
      #[cfg(feature = "docgen")]
      Block::Meta => self.out.push_str("<pre>"),
      Block::Section3 | Block::Section4 => self.out.push_str("<div style='padding-left: 0.5em'>"),
      Block::Mono | Block::TermRef => {}
      Block::Inline => self.skip.push(),
    }
    self.stack.push(block);
  }

  /// Leave a block
  fn end(&mut self, block: Block) {
    self.set_font(Font::Plain);
    let _block: Option<Block> = self.stack.pop();
    match block {
      #[cfg(feature = "docgen")]
      Block::Header => self.blank_line(),
      Block::Section2 | Block::Section3 | Block::Section4 => self.out.push_str("</div>"),
      Block::Inline => self.skip.pop(),
      Block::ItemTerm => self.out.push_str("</dt>\n"),
      Block::ItemBody if self.in_definition_list() => self.out.push_str("</dd>\n"),
      Block::ItemBody => self.out.push_str("</li>\n"),
      Block::DefinitionList => self.out.push_str("</dl>\n"),
      Block::Paragraph => self.out.push_str("</p>"),
      Block::Mono | Block::TermRef => {}
      #[cfg(feature = "docgen")]
      Block::Meta => self.out.push_str("</pre>"),
    }
  }
}

/// State of the markdown renderer
#[derive(Debug, Default)]
pub(super) struct Markdown {
  /// Rendered text.
  out:         String,
  /// Current font.
  font:        Font,
  /// Text to leave out of a short document.
  skip:        Skip,
  /// Number of monospaced blocks around the current text.
  mono:        usize,
  /// Description of the current definition list element: `None` outside of those lists.
  description: Option<&'static str>,
  /// The first header is for the app itself, the rest of them are for commands.
  #[cfg(feature = "docgen")]
  app_named:   bool,
}

impl Markdown {
  /// Render all the tokens
  pub(super) fn render(&mut self, tokens: &[Token], full: bool) {
    let mut remaining = tokens.iter().peekable();
    while let Some(token) = remaining.next() {
      match *token {
        Token::Text(ref text, style) => self.text(text, style, full),
        Token::BlockStart(block) => {
          let empty = remaining.peek() == Some(&&Token::BlockEnd(Block::ItemTerm));
          self.start(block, empty);
        }
        Token::BlockEnd(block) => self.end(block),
      }
    }
  }

  /// Get the rendered document
  pub(super) fn finish(mut self) -> String {
    self.set_font(Font::Plain);
    self.out
  }

  /// Switch to a different font
  fn set_font(&mut self, font: Font) {
    self.out.push_str(self.font.markdown().1);
    self.out.push_str(font.markdown().0);
    self.font = font;
  }

  /// Make it so new text is separated by an empty line
  #[cfg(feature = "docgen")]
  fn blank_line(&mut self) {
    if !(self.out.is_empty() || self.out.ends_with("\n\n")) {
      self.out.push_str("\n\n");
    }
  }

  /// Make it so new text starts on a new line
  fn new_line(&mut self) {
    if !(self.out.is_empty() || self.out.ends_with('\n')) {
      self.out.push('\n');
    }
  }

  /// Render a line of code inside of a list element
  fn code_line(&mut self, text: &str) {
    self.out.push_str("  ");
    self.out.push_str(text);
    self.out.push('\n');
  }

  /// Render a text fragment
  fn text(&mut self, input: &str, style: Style, full: bool) {
    if self.skip.enabled() {
      return;
    }
    self.set_font(Font::from(style));
    let mut code_block = false;
    for chunk in split(input) {
      match chunk {
        Chunk::Code(text) if code_block => self.code_line(text),
        Chunk::Code(text) => {
          code_block = true;
          self.out.push_str("\n\n  ```text\n");
          self.code_line(text);
        }
        #[cfg(feature = "docgen")]
        Chunk::TickedCode(text) => {
          self.new_line();
          self.code_line(text);
        }
        Chunk::Raw(text, _) if code_block => {
          code_block = false;
          self.out.push_str("\n  ```\n");
          self.words(text);
        }
        Chunk::Raw(text, _) => self.words(text),
        Chunk::Paragraph if !full => {
          self.skip.enable();
          break;
        }
        Chunk::Paragraph if self.description.is_some() => self.out.push_str("\n\n  "),
        Chunk::Paragraph => self.out.push_str("\n\n"),
        Chunk::LineBreak => self.out.push('\n'),
      }
    }
    if code_block {
      self.out.push_str("  ```\n");
    }
  }

  /// Render text without any newlines, brackets can't turn into a link in monospaced text
  fn words(&mut self, text: &str) {
    if self.mono > 0 {
      self.out.push_str(&text.replace('[', "\\[").replace(']', "\\]"));
    } else {
      self.out.push_str(text);
    }
  }

  /// Enter a block, `empty` indicates a term without any text
  fn start(&mut self, block: Block, empty: bool) {
    self.set_font(Font::Plain);
    match block {
      #[cfg(feature = "docgen")]
      Block::Header => {
        self.blank_line();
        self.out.push_str(if self.app_named { "## " } else { "# " });
        self.app_named = true;
      }
      Block::ItemTerm | Block::Section4 => {
        let (marker, separator) = if empty { ("  ", " ") } else { ("- ", " &mdash; ") };
        self.new_line();
        self.out.push_str(marker);
        self.description = self.description.and(Some(separator));
      }
      Block::ItemBody => {
        self.out.push_str(self.description.unwrap_or_default());
        self.new_line();
        self.out.push_str("  ");
      }
      Block::DefinitionList => self.description = Some(" &mdash; "),
      Block::Paragraph => self.out.push('\n'),
      #[cfg(feature = "docgen")]
      Block::Meta => self.mono = self.mono.saturating_add(1),
      Block::Mono => self.mono = self.mono.saturating_add(1),
      Block::Section3 => self.out.push_str("### "),
      Block::Section2 | Block::TermRef => {}
      Block::Inline => self.skip.push(),
    }
  }

  /// Leave a block
  fn end(&mut self, block: Block) {
    self.set_font(Font::Plain);
    match block {
      #[cfg(feature = "docgen")]
      Block::Header => self.out.push('\n'),
      Block::Paragraph | Block::Section3 | Block::Section2 | Block::Section4 => self.out.push('\n'),
      Block::Inline => self.skip.pop(),
      Block::ItemBody if self.description.is_some() => self.out.push('\n'),
      Block::ItemTerm | Block::TermRef | Block::ItemBody => {}
      Block::DefinitionList => {
        self.description = None;
        self.out.push('\n');
      }
      #[cfg(feature = "docgen")]
      Block::Meta => self.mono = self.mono.saturating_sub(1),
      Block::Mono => self.mono = self.mono.saturating_sub(1),
    }
  }
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use crate::Doc;

  #[test]
  fn transitions_are_okay() -> Result<(), ComparisonFailure<String, &'static str>> {
    let mut doc = Doc::default();
    doc.emphasis("Usage: "); // bold
    doc.literal("my_program"); // bold + tt
    ensure_eq(
      doc.render_html(true, false),
      "<b>Usage: </b><tt><b>my_program</b></tt>",
      "each font closes its tags before the next one starts",
    )
    .map(drop)
  }
}
