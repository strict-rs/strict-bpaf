//! Text formatting rules of help messages.

/// Iterator over the chunks of a text fragment, created by [`split`]
pub(super) struct Splitter<'a> {
  /// Text that is not split yet.
  input: &'a str,

  /// Position relative to a fenced code block.
  #[cfg(feature = "docgen")]
  code: Code,
}

/// Position relative to a fenced code block
#[cfg(feature = "docgen")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum Code {
  /// Outside.
  No,
  /// At the line that opens the block.
  First,
  /// Inside, or at the line that closes the block.
  Rest,
}

/// Split payload into chunks annotated with character width and containing no newlines according
/// to text formatting rules
pub(super) const fn split(input: &str) -> Splitter<'_> {
  Splitter {
    input,
    #[cfg(feature = "docgen")]
    code: Code::No,
  }
}

/// A piece of text without any newlines, or a newline that has to be kept
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(super) enum Chunk<'a> {
  /// A word or a space along with its width in characters.
  Raw(&'a str, usize),
  /// A line indented by four spaces, indentation is stripped.
  Code(&'a str),
  /// A line of a fenced block, including the fence.
  #[cfg(feature = "docgen")]
  TickedCode(&'a str),
  /// Blank line.
  Paragraph,
  /// Newline followed by a space.
  LineBreak,
}

impl<'a> Splitter<'a> {
  /// Take the rest of the current line, leave the newline that ends it in place
  fn take_line(&mut self) -> &'a str {
    let line_end = self.input.find('\n').unwrap_or(self.input.len());
    let (line, rest) = self.input.split_at_checked(line_end).unwrap_or((self.input, ""));
    self.input = rest;
    line
  }

  /// Take a line of a fenced code block
  #[cfg(feature = "docgen")]
  fn ticked_line(&mut self) -> Chunk<'a> {
    self.code = if self.code == Code::Rest && self.input.starts_with("```") {
      Code::No
    } else {
      Code::Rest
    };
    let line = self.take_line();
    // a blank line after the closing fence separates paragraphs
    if !(self.code == Code::No && self.input.starts_with("\n\n")) {
      self.input = self.input.strip_prefix('\n').unwrap_or(self.input);
    }
    Chunk::TickedCode(line)
  }

  /// Decide what a newline means judging by the text after it
  fn newline(&mut self, tail: &'a str) -> Chunk<'a> {
    if let Some(code) = tail.strip_prefix("    ") {
      self.input = code;
      return Chunk::Code(self.take_line());
    }
    if let Some(paragraph) = tail.strip_prefix('\n') {
      #[cfg(feature = "docgen")]
      if paragraph.starts_with("```") {
        self.code = Code::First;
      }
      // an indented block needs its newline to be recognized
      self.input = if paragraph.starts_with("    ") { tail } else { paragraph };
      return Chunk::Paragraph;
    }
    if let Some(line) = tail.strip_prefix(' ') {
      self.input = line;
      return Chunk::LineBreak;
    }
    self.input = tail;
    Chunk::Raw(" ", 1)
  }
}

impl<'a> Iterator for Splitter<'a> {
  type Item = Chunk<'a>;

  // 1. paragraphs are separated by a blank line.
  // 2. code blocks are aligned by 4 spaces and are kept intact
  // 3. linebreaks followed by space are preserved
  // 4. leftovers are fed word by word
  // 5. everything between "^```" is passed as is

  // 1. "\n\n" = Paragraph
  // 2. "\n " = LineBreak
  // 3. "\n" = " "
  // 4. "\n    " = code block
  // 5. take next word

  fn next(&mut self) -> Option<Self::Item> {
    if self.input.is_empty() {
      return None;
    }
    #[cfg(feature = "docgen")]
    if self.code != Code::No {
      return Some(self.ticked_line());
    }
    if let Some(tail) = self.input.strip_prefix('\n') {
      return Some(self.newline(tail));
    }
    if let Some(tail) = self.input.strip_prefix(' ') {
      self.input = tail;
      return Some(Chunk::Raw(" ", 1));
    }
    let word_end = self.input.find(['\n', ' ']).unwrap_or(self.input.len());
    let (word, rest) = self.input.split_at_checked(word_end)?;
    self.input = rest;
    Some(Chunk::Raw(word, word.chars().count()))
  }
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Chunk;
  use super::split;

  /// Outcome of splitting a text.
  type SplitCheck = Result<(), ComparisonFailure<Vec<Chunk<'static>>, Vec<Chunk<'static>>>>;

  #[test]
  fn space_code_block() -> SplitCheck {
    ensure_eq(
      split("a\n\n    a\n    b\n\ndf\n\n    c\n    d\n").collect(),
      vec![
        Chunk::Raw("a", 1),
        Chunk::Paragraph,
        Chunk::Code("a"),
        Chunk::Code("b"),
        Chunk::Paragraph,
        Chunk::Raw("df", 2),
        Chunk::Paragraph,
        Chunk::Code("c"),
        Chunk::Code("d"),
        Chunk::Raw(" ", 1),
      ],
      "indented lines are kept intact",
    )
    .map(drop)
  }

  #[test]
  #[cfg(feature = "docgen")]
  fn ticks_code_block() -> SplitCheck {
    ensure_eq(
      split("a\n\n```text\na\nb\n```\n\ndf\n\n```\nc\nd\n```\n").collect(),
      vec![
        Chunk::Raw("a", 1),
        Chunk::Paragraph,
        Chunk::TickedCode("```text"),
        Chunk::TickedCode("a"),
        Chunk::TickedCode("b"),
        Chunk::TickedCode("```"),
        Chunk::Paragraph,
        Chunk::Raw("df", 2),
        Chunk::Paragraph,
        Chunk::TickedCode("```"),
        Chunk::TickedCode("c"),
        Chunk::TickedCode("d"),
        Chunk::TickedCode("```"),
      ],
      "fenced lines are kept intact along with the fence",
    )
    .map(drop)
  }

  #[test]
  fn line_breaking_rules() -> SplitCheck {
    ensure_eq(
      split("one\ntwo\n three\n\nfour").collect(),
      vec![
        Chunk::Raw("one", 3),
        Chunk::Raw(" ", 1),
        Chunk::Raw("two", 3),
        Chunk::LineBreak,
        Chunk::Raw("three", 5),
        Chunk::Paragraph,
        Chunk::Raw("four", 4),
      ],
      "only newlines before a space or a blank line are kept",
    )
    .map(drop)
  }
}
