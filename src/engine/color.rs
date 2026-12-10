//! Terminal colors.

use std::borrow::Cow;

#[cfg(feature = "color")]
use owo_colors::OwoColorize as _;
#[cfg(feature = "color")]
use supports_color::Stream;
#[cfg(feature = "color")]
use supports_color::on;

use super::buffer::Style;
use super::doc::ColorChoice;

/// Set of colors to use
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub(super) enum Color {
  /// No styling at all.
  #[default]
  Monochrome,
  /// Bold and underlined text, red for errors.
  #[cfg(feature = "color")]
  Dull,
  /// A color for each style. Enabling both sets of colors selects the dull one.
  #[cfg(all(feature = "bright-color", not(feature = "dull-color")))]
  Bright,
}

#[cfg(feature = "color")]
impl Color {
  /// Colors selected with a cargo feature.
  #[cfg(not(all(feature = "bright-color", not(feature = "dull-color"))))]
  const PREFERRED: Self = Self::Dull;
  /// Colors selected with a cargo feature.
  #[cfg(all(feature = "bright-color", not(feature = "dull-color")))]
  const PREFERRED: Self = Self::Bright;
}

impl From<ColorChoice> for Color {
  #[cfg(feature = "color")]
  fn from(choice: ColorChoice) -> Self {
    match choice {
      ColorChoice::Auto if on(Stream::Stdout).is_some() && on(Stream::Stderr).is_some() => Self::PREFERRED,
      ColorChoice::Always => Self::Dull,
      ColorChoice::Auto | ColorChoice::Never => Self::Monochrome,
    }
  }

  #[cfg(not(feature = "color"))]
  fn from(_choice: ColorChoice) -> Self {
    Self::Monochrome
  }
}

/// Add escape sequences for a style
#[cfg(feature = "color")]
pub(super) fn paint(color: Color, style: Style, text: &str) -> Cow<'_, str> {
  Cow::Owned(match (color, style) {
    (Color::Monochrome, _) | (_, Style::Text) => return Cow::Borrowed(text),
    (Color::Dull, Style::Emphasis) => text.underline().bold().to_string(),
    (Color::Dull, Style::Literal) => text.bold().to_string(),
    (Color::Dull, Style::Metavar) => text.underline().to_string(),
    (Color::Dull, Style::Invalid) => text.bold().red().to_string(),
    #[cfg(all(feature = "bright-color", not(feature = "dull-color")))]
    (Color::Bright, Style::Emphasis) => text.yellow().bold().to_string(),
    #[cfg(all(feature = "bright-color", not(feature = "dull-color")))]
    (Color::Bright, Style::Literal) => text.green().bold().to_string(),
    #[cfg(all(feature = "bright-color", not(feature = "dull-color")))]
    (Color::Bright, Style::Metavar) => text.blue().bold().to_string(),
    #[cfg(all(feature = "bright-color", not(feature = "dull-color")))]
    (Color::Bright, Style::Invalid) => text.red().bold().to_string(),
  })
}

/// Keep the text as is, there are no colors without a cargo feature
#[cfg(not(feature = "color"))]
pub(super) const fn paint(_color: Color, _style: Style, text: &str) -> Cow<'_, str> {
  Cow::Borrowed(text)
}
