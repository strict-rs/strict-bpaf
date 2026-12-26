// help needs to support following features:
// - linebreak - insert linebreak whenever
// - newline - start text on a new line, don't start a new line if not already at one
// - margin - start text at some offset at a new line
// - tabstop - all tabstops are aligned within a section
// - section title - "usage", "available options", "available positionals", etc. starts a new
//   section - resets tabstops
// - literal text user needs to type - flags, command names, etc.
// - metavar - meta placehoder user needs to write something
// - subsection title - two spaces + text, used for adjacent groups

// help might want to render it:
// - monochrome - default mode
// - bright/dull/custom colors
// - export to markdown and groff
//
// monochrome and colors are rendered with different widths so tabstops are out of buffer rendering

// text formatting rules:
//
// want to be able to produce both brief and full versions of the documentation, it only makes
// sense to look for that in the plain text...
// - "\n " => hard line break, inserted always
// - "\n\n" => paragraphs are separated by this, only the first one in inserted unless in "full"
//   mode
// // - "\n" => converted to spaces, text flows to the current margin value
//
// tabstops are aligned the same position within a section, tabstop sets a temporary margin for all
// the soft linebreaks, tabstop
//
// margin sets the minimal offset for any new text and retained until new margin is set:
// "hello" [margin 8] "world" is rendered as "hello   world"

use std::iter;

use super::buffer::Block;
use super::buffer::Skip;
use super::buffer::Style;
use super::buffer::Token;
use super::color::Color;
use super::color::paint;
use super::splitter::Chunk;
use super::splitter::split;

/// Widest term that still has its description on the same line.
const MAX_TAB: usize = 24;

/// Default width of a help message.
pub(super) const MAX_WIDTH: usize = 100;

/// Position after a line of code: whatever follows it doesn't fit and goes to a new line.
const FULL_LINE: usize = 1_000_000;

/// Space to leave before the next text, unless there's nothing before it
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd)]
enum Gap {
  /// Continue the line.
  #[default]
  None,
  /// Start a new line.
  Line,
  /// Leave a blank line.
  Blank,
}

/// State of a terminal renderer
#[derive(Debug, Default)]
pub(super) struct Console {
  /// Include everything, not just the first paragraphs.
  full:           bool,
  /// Colors to use.
  color:          Color,
  /// Wrap the text at this column.
  max_width:      usize,
  /// Rendered text.
  out:            String,
  /// Offset of term descriptions.
  tabstop:        usize,
  /// Current column.
  char_pos:       usize,
  /// Offsets set by the blocks around the current text.
  margins:        Vec<usize>,
  /// Text to leave out of a short message.
  skip:           Skip,
  /// Space to leave before the next text.
  gap:            Gap,
  /// Description starts with the next text, keep it apart from its term.
  pending_margin: bool,
}

impl Console {
  /// Start with an empty terminal
  #[allow(
    clippy::single_call_fn,
    reason = "progress of the renderer stays private, callers choose only what to show and how wide it can be"
  )]
  pub(super) fn new(full: bool, color: Color, max_width: usize) -> Self {
    Self {
      full,
      color,
      max_width,
      ..Self::default()
    }
  }

  /// Render all the tokens
  pub(super) fn render(&mut self, mut tokens: &[Token]) {
    self.set_tabstop(tokens);
    while let Some((token, tail)) = tokens.split_first() {
      if *token == Token::BlockStart(Block::Section4)
        && let Some(rest) = self.standalone_heading(tail)
      {
        tokens = rest;
      } else {
        self.render_token(token);
        tokens = tail;
      }
    }
  }

  /// Render one fragment at the current indentation.
  fn render_token(&mut self, token: &Token) {
    match *token {
      Token::Text(ref text, style) => self.text(text, style),
      Token::BlockStart(block) => self.start(block),
      Token::BlockEnd(block) => self.end(block),
    }
  }

  /// Get the rendered text
  pub(super) fn finish(mut self) -> String {
    if self.gap != Gap::None {
      self.out.push('\n');
    }
    self.out
  }

  /// Align descriptions by the widest term up to [`MAX_TAB`]
  fn set_tabstop(&mut self, tokens: &[Token]) {
    let mut widest = 0_usize;
    let mut current: Option<usize> = None;
    for token in tokens {
      match *token {
        Token::Text(ref text, _) => current = current.map(|width| width.saturating_add(text.chars().count())),
        Token::BlockStart(Block::ItemTerm) => current = Some(0),
        Token::BlockEnd(Block::ItemTerm) => {
          let width = current.take().filter(|width| *width <= MAX_TAB);
          widest = widest.max(width.unwrap_or(0));
        }
        Token::BlockStart(_) | Token::BlockEnd(_) => {}
      }
    }
    self.tabstop = widest.saturating_add(4);
  }

  /// Move to the right
  fn pad(&mut self, width: usize) {
    self.out.extend(iter::repeat_n(' ', width));
    self.char_pos = self.char_pos.saturating_add(width);
  }

  /// Move to the next line
  fn newline(&mut self) {
    self.out.push('\n');
    self.char_pos = 0;
  }

  /// Render a text fragment
  fn text(&mut self, input: &str, style: Style) {
    if self.skip.enabled() {
      return;
    }
    for chunk in split(input) {
      match chunk {
        Chunk::Raw(text, width) => self.raw(text, width, style),
        Chunk::Code(text) => self.raw(text, FULL_LINE, style),
        #[cfg(feature = "docgen")]
        Chunk::TickedCode(text) => self.raw(text, FULL_LINE, style),
        Chunk::Paragraph if !self.full => {
          self.newline();
          self.skip.enable();
          return;
        }
        Chunk::Paragraph | Chunk::LineBreak => self.newline(),
      }
    }
  }

  /// Leave a space between blocks
  fn separate(&mut self) {
    if self.gap > Gap::None && !self.out.ends_with('\n') {
      self.newline();
    }
    if self.gap == Gap::Blank && !self.out.ends_with("\n\n") {
      self.out.push('\n');
    }
  }

  /// Render text without any newlines, wrap it if it doesn't fit
  fn raw(&mut self, text: &str, width: usize, style: Style) {
    if !self.out.is_empty() {
      self.separate();
    }
    let wraps = !self.out.is_empty() && self.char_pos.saturating_add(text.len()) > self.max_width;
    if wraps {
      self.out = self.out.trim_end().to_owned();
      self.newline();
    }
    // a newline replaces the space it is inserted at
    if wraps && text == " " {
      return;
    }

    let missing = self.margins.last().map_or(0, |margin| margin.saturating_sub(self.char_pos));
    self.pad(missing);
    if self.pending_margin && self.char_pos >= MAX_TAB.saturating_add(4) {
      self.pad(2_usize.saturating_sub(missing));
    }

    self.gap = Gap::None;
    self.pending_margin = false;
    self.out.push_str(&paint(self.color, style, text));
    self.char_pos = self.char_pos.saturating_add(width);
  }

  /// Surround a term with ticks when there are no colors to tell it apart
  fn tick(&mut self) {
    if self.color == Color::Monochrome {
      self.out.push('`');
      self.char_pos = self.char_pos.saturating_add(1);
    }
  }

  /// Enter a block
  fn start(&mut self, block: Block) {
    let margin = self.margins.last().copied().unwrap_or(0);
    match block {
      #[cfg(feature = "docgen")]
      Block::Header => {
        self.gap = self.gap.max(Gap::Line);
        self.margins.push(margin);
      }
      Block::Section2 => {
        self.gap = self.gap.max(Gap::Line);
        self.margins.push(margin);
      }
      Block::Section3 | Block::Section4 => {
        self.gap = self.gap.max(Gap::Line);
        self.margins.push(margin.saturating_add(2));
      }
      Block::ItemTerm => {
        self.gap = self.gap.max(Gap::Line);
        self.margins.push(margin.saturating_add(4));
      }
      Block::ItemBody => {
        self.margins.push(margin.saturating_add(self.tabstop).saturating_add(2));
        self.pending_margin = true;
      }
      Block::Inline => self.skip.push(),
      Block::Paragraph => self.margins.push(margin),
      #[cfg(feature = "docgen")]
      Block::Meta => {}
      Block::DefinitionList | Block::Mono => {}
      Block::TermRef => self.tick(),
    }
  }

  /// Leave a block. Every block restores the margin before it, including the ones that don't set
  /// one: text after an inline block starts at the margin of the block outside.
  fn end(&mut self, block: Block) {
    let _margin: Option<usize> = self.margins.pop();
    match block {
      Block::ItemBody => self.pending_margin = false,
      #[cfg(feature = "docgen")]
      Block::Header | Block::Meta => {}
      Block::Section2 | Block::Section3 | Block::Section4 | Block::ItemTerm | Block::DefinitionList | Block::Mono => {}
      Block::Inline => self.skip.pop(),
      Block::Paragraph => self.gap = Gap::Blank,
      Block::TermRef => self.tick(),
    }
  }
  /// A section immediately followed by its closing paragraph has no visible detail rows.
  /// Render its syntax as a single row without widening the description column.
  #[allow(
    clippy::single_call_fn,
    reason = "recognize a complete heading and its empty paragraph before consuming either from the console input"
  )]
  fn standalone_heading<'a>(&mut self, tokens: &'a [Token]) -> Option<&'a [Token]> {
    let end = tokens.iter().position(|token| *token == Token::BlockEnd(Block::Section4))?;
    let (heading, suffix) = tokens.split_at_checked(end)?;
    let &[
      Token::BlockEnd(Block::Section4),
      Token::BlockStart(Block::Paragraph),
      Token::BlockEnd(Block::Paragraph),
      ref rest @ ..,
    ] = suffix
    else {
      return None;
    };
    self.start(Block::ItemTerm);
    for fragment in heading {
      self.render_token(fragment);
    }
    self.end(Block::ItemTerm);
    Some(rest)
  }
}
