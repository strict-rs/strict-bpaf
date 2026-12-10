//
use bpaf::Bpaf;
use bpaf::doc::Style;

const ARG: &[(&str, Style)] = &[("Very", Style::Emphasis), (" important argument", Style::Text)];

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument("N"), help(ARG))]
  number: u32,
}
