//
use std::ffi::OsString;

//
use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::literal;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(external(execs))]
  exec:   Option<Vec<OsString>>,
  #[bpaf(long, short)]
  /// Regular top level switch
  switch: bool,
}

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(adjacent)]
struct Exec {
  /// Spawn a process for each file found
  #[bpaf(long("exec"))]
  start: (),

  #[bpaf(
        any("COMMAND", |word: OsString| (word != ";").then_some(word)),
        some("Command and arguments, {} will be replaced with a file name")
    )]
  /// Command and arguments, {} will be replaced with a file name
  body: Vec<OsString>,

  #[bpaf(external(is_semi))]
  end: (),
}

#[allow(
  clippy::single_call_fn,
  reason = "combinatoric parser stands in for a missing attribute"
)]
fn is_semi() -> impl Parser<()> {
  // derive has no attribute for `literal`
  literal(";")
}

// a different alternative would be to put a singular Exec
#[allow(
  clippy::single_call_fn,
  reason = "derived parser keeps the markers, this one drops them"
)]
fn execs() -> impl Parser<Option<Vec<OsString>>> {
  exec().map(|parsed| parsed.body).optional()
}
