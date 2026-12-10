//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;

//
use super::shared::State;
use super::shared::toggle_option;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  turbo:    bool,
  backing:  State,
  xinerama: State,
}

pub(super) fn options() -> OptionParser<Options> {
  let backing = toggle_option("backing", "Enable or disable backing")
    .fallback(State::Off)
    .debug_fallback();
  let xinerama = toggle_option("xinerama", "enable or disable Xinerama")
    .fallback(State::On)
    .debug_fallback();
  let turbo = short('t').long("turbo").help("Engage the turbo mode").switch();
  construct!(Options {
    turbo,
    backing,
    xinerama,
  })
  .to_options()
}
