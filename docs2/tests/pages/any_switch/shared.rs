//
use bpaf::Parser;
use bpaf::any;
use bpaf::doc::Style;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum State {
  On,
  Off,
}

pub(super) fn toggle_option(name: &'static str, help: &'static str) -> impl Parser<State> {
  // parse +name and -name into a state
  any::<String, _, _>(name, move |word| match word.strip_suffix(name)? {
    "+" => Some(State::On),
    "-" => Some(State::Off),
    _ => None,
  })
  // set a custom usage and help metavariable
  .metavar(
    &[
      ("+", Style::Literal),
      (name, Style::Literal),
      (" | ", Style::Text),
      ("-", Style::Literal),
      (name, Style::Literal),
    ][..],
  )
  // set a custom help description
  .help(help)
  // apply this parser to all unconsumed items
  .anywhere()
}
