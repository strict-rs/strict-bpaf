//
use bpaf::Bpaf;
use bpaf::Parser;

//
use super::shared::State;
use super::shared::toggle_option;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Engage the turbo mode
  #[bpaf(short, long)]
  turbo:    bool,
  #[bpaf(external(backing), fallback(State::Off), debug_fallback)]
  backing:  State,
  #[bpaf(external(xinerama), fallback(State::On), debug_fallback)]
  xinerama: State,
}

#[allow(
  clippy::single_call_fn,
  reason = "`external` finds this parser by the name of the first toggle"
)]
fn backing() -> impl Parser<State> {
  toggle_option("backing", "Enable or disable backing")
}

#[allow(
  clippy::single_call_fn,
  reason = "the second toggle has its own default, so it needs its own parser"
)]
fn xinerama() -> impl Parser<State> {
  toggle_option("xinerama", "enable or disable Xinerama")
}
