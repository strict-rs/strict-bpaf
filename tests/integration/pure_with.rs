//! Values that are computed instead of being parsed.

use std::fmt::Debug;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::positional;
use bpaf::pure;
use bpaf::pure_with;
use bpaf::short;

use super::parses;
use super::stderr;

#[test]
fn default_value_using_pure_with_ok() -> Result<(), impl Debug> {
  // ~ this is a bit artifactial (it's better to use fallback_with instead actually),
  // but this example demonstrates the concept
  let number = short('t').argument::<u32>("N");
  let computed = pure_with::<_, _, String>(|| Ok(42));

  let opts = construct!([number, computed]).to_options();

  parses(&opts, &["-t", "87"], 87)?;
  parses(&opts, &[], 42)
}

#[test]
fn default_value_using_pure_with_err() -> Result<(), impl Debug> {
  let number = short('t').argument::<u32>("N");
  let computed = pure_with::<_, _, String>(|| Err(String::from("some-err")));

  let opts = construct!([number, computed]).to_options();
  stderr(&opts, &[], "some-err")
}

#[test]
fn default_value_using_pure_with_ok_for_some() -> Result<(), impl Debug> {
  let user_seeds = positional::<u32>("SEED").some("at least one required");
  let last_seeds = pure_with::<_, _, String>(|| {
    // ~ trying to lookup the last used seeds
    Ok(vec![3, 5, 7, 11])
  });
  let seeds = construct!([user_seeds, last_seeds]).to_options();

  parses(&seeds, &["23", "59"], vec![23, 59])?;
  parses(&seeds, &[], vec![3, 5, 7, 11])
}

#[test]
fn default_value_using_pure_with_err_for_some() -> Result<(), impl Debug> {
  let user_seeds = positional::<u32>("SEED").some("at least one required");
  let last_seeds = pure_with(|| {
    // ~ trying to lookup the last used seeds but failing - parser fails, fallback works
    Err("oh, no!")
  });
  let default_seeds = pure(vec![1, 2]);
  let seeds = construct!([user_seeds, last_seeds, default_seeds]).to_options();

  parses(&seeds, &["23", "59"], vec![23, 59])?;
  parses(&seeds, &[], vec![1, 2])
}
