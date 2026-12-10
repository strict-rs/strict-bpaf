//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(short, long)]
  /// Opt in for premium serivces
  pub(super) premium:  bool,
  #[bpaf(external(cmd), many)]
  pub(super) commands: Vec<Cmd>,
}

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
pub(super) enum Cmd {
  #[bpaf(command, adjacent)]
  /// Performs eating action
  Eat(#[bpaf(positional("FOOD"))] String),
  #[bpaf(command, adjacent)]
  /// Performs drinking action
  Drink {
    /// Are you going to drink coffee?
    coffee: bool,
  },
  #[bpaf(command, adjacent)]
  /// Performs taking a nap action
  Sleep {
    #[bpaf(argument("HOURS"))]
    time: usize,
  },
}
