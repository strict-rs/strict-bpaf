//
use bpaf::Bpaf;
/// suggest completions for the input
#[allow(
  clippy::single_call_fn,
  reason = "an attribute is not a good place for a closure of this size"
)]
fn completer(input: &String) -> Vec<(&'static str, Option<&'static str>)> {
  let names = ["Yuri", "Lupusregina", "Solution", "Shizu", "Entoma"];
  names
    .iter()
    .filter(|name| name.starts_with(input))
    .map(|name| (*name, None))
    .collect::<Vec<_>>()
}

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(short, long, argument("NAME"), complete(completer))]
  /// Specify character's name
  name: String,
}
