//
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Cmd {
  flag: bool,
  arg:  usize,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  flag: bool,
  cmd:  Cmd,
}

#[allow(
  clippy::single_call_fn,
  reason = "command has a flag with the same name as the outer parser, a function keeps them apart"
)]
fn cmd() -> impl Parser<Cmd> {
  let flag = long("flag").help("This flag is specific to command").switch();
  let arg = long("arg").argument::<usize>("ARG");
  construct!(Cmd {
    flag,
    arg
  })
  .to_options()
  .descr("Command to do something")
  .command("cmd")
  // you can chain add extra short and long names
  .short('c')
}

pub(super) fn options() -> OptionParser<Options> {
  let flag = long("flag").help("This flag is specific to the outer layer").switch();
  construct!(Options { flag, cmd() }).to_options()
}
