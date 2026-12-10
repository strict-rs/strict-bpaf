//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::appname;
use bpaf::construct;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  user:    String,
  appname: String,
}

pub(super) fn options() -> OptionParser<Options> {
  let user = short('u')
    .long("user")
    .help("Specify user name")
    // you can specify exact type argument should produce
    // for as long as it implements `FromStr`
    .argument::<String>("NAME");

  construct!(Options { user, appname() }).to_options()
}
