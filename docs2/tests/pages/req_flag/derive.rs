//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
pub(super) enum Style {
  /// Show assembly using Intel style
  Intel,
  /// Show assembly using AT&T style
  Att,
  /// Show llvm-ir
  Llvm,
}

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(fallback(Report::Undecided))]
pub(super) enum Report {
  /// Include detailed report
  Detailed,
  /// Include minimal report
  Minimal,
  #[bpaf(skip)]
  /// No preferences
  Undecided,
}

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// You must agree to perform the action
  agree:  (),
  // external here uses explicit reference to function `style`
  // generated above
  #[bpaf(external(style))]
  style:  Style,
  // here reference is implicit and derived from field name: `report`
  #[bpaf(external)]
  report: Report,
}
