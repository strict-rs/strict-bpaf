//! Ready to use parsers.

use std::fmt::Debug;

use bpaf::Parser as _;
use bpaf::batteries::toggle_flag;
use bpaf::short;

use super::parses;

#[test]
fn test_toggle_flag() -> Result<(), impl Debug> {
  #[derive(Copy, Clone, Debug, PartialEq, Eq)]
  enum Flag {
    Yes,
    No,
  }

  let parser = toggle_flag(short('y'), Flag::Yes, short('n'), Flag::No).to_options();

  parses(&parser, &[], None)?;

  parses(&parser, &["-y", "-y", "-n"], Some(Flag::No))?;

  parses(&parser, &["-y", "-y", "-n", "-y"], Some(Flag::Yes))
}
