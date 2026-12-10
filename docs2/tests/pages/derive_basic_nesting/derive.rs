//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
pub(super) enum Format {
  /// Produce output in HTML format
  Html,
  /// Produce output in Markdown format
  Markdown,
  /// Produce output in manpage format
  Manpage,
}

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// File to process
  input:  String,
  #[bpaf(external(format))]
  format: Format,
}
