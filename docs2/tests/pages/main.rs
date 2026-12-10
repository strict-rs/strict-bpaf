//! Renders the per-feature example pages in `../src/docs2/` by running real parsers.
//!
//! Every directory next to this file is a page, and the module with its name renders it, see
//! `AGENTS.md`.

use docs2::PAGE_USER;
use docs2::Page;
use docs2::PageError;
use strict_standard::EnvironmentChange;
use strict_test_support::CapturedBinary;
use strict_test_support::PredicateFailure;
use strict_test_support::TestFailure;
use strict_test_support::capture_ignored_test_with;

/// Why a page test failed.
#[derive(Debug, thiserror::Error)]
enum PageFailure {
  /// The rendering process could not run, or it failed. Its captured output is inside.
  #[error(transparent)]
  Render(#[from] TestFailure),
  /// The page could not be built.
  #[error(transparent)]
  Page(#[from] PageError),
  /// A page was rendered for a user other than [`PAGE_USER`].
  #[error(transparent)]
  Leak(#[from] Box<PredicateFailure<CapturedBinary>>),
}

/// Run the ignored test `test_path` in a child process with `USER` set to `user`.
fn render_as(test_path: &str, user: &str) -> Result<CapturedBinary, TestFailure> {
  capture_ignored_test_with(test_path, |request| {
    request.environment.push(EnvironmentChange::Set {
      name:  "USER".into(),
      value: user.into(),
    });
  })
}

/// Path of the module at path `module` inside of this crate.
fn path_in_crate(module: &str) -> &str {
  module.split_once("::").map_or(module, |(_, path)| path)
}

/// Page that the module at path `module` renders from `script`. The module and the page have the
/// same name, the module at the crate root has the same name as the directory with the sources.
fn page_of<'a>(module: &'a str, script: &'a str) -> Page<'a> {
  let path = path_in_crate(module);
  Page {
    name: path.rsplit_once("::").map_or(path, |(_, name)| name),
    source: path.split_once("::").map_or(path, |(directory, _)| directory),
    script,
  }
}

/// Render the page of the module at path `module` in a child process with a fixed environment.
fn render_in_child(module: &str) -> Result<(), PageFailure> {
  render_as(&format!("{}::render", path_in_crate(module)), PAGE_USER)?
    .ensure_success("render the documentation page")
    .map(drop)?;
  Ok(())
}

/// Tests that render the page of the module they are in, and check the parsers it shows.
///
/// The argument names the parsers next to `cases.md`: `both` for `combine.rs` and `derive.rs`,
/// which must agree, `combine` or `derive` for one of them, and `example` for a page that shows and
/// runs the workspace example with the name of the page.
///
/// `page!(both, "shared.rs")` is for two parsers that use items from this file, the page shows them
/// after each parser.
///
/// A module inside of a page module renders one more page with the `combine.rs` next to it:
/// `page!(combine of super, "script.md", Shown)` takes the script from this file and shows the
/// imports, `Hidden` leaves them out.
macro_rules! page {
  (both) => {
    page!(@both None);
  };
  (both, $shared:literal) => {
    page!(@both Some($shared));
  };
  (@both $shared:expr) => {
    page!(@tests "cases.md", docs2::Both { derive: derive::options, combine: combine::options, shared: $shared });
    page!(@invariants combine derive);
  };
  (combine) => {
    page!(@single "cases.md", Combine, combine::options, Hidden);
    page!(@invariants combine);
  };
  (derive) => {
    page!(@single "cases.md", Derive, derive::options, Hidden);
    page!(@invariants derive);
  };
  (example) => {
    page!(@tests "cases.md", docs2::Example);
  };
  (combine of super, $script:literal, $imports:ident) => {
    page!(@single $script, Combine, super::combine::options, $imports);
  };
  (@single $script:literal, $style:ident, $options:path, $imports:ident) => {
    page!(@tests $script, docs2::Single {
      style: docs2::Style::$style,
      options: $options,
      imports: docs2::Imports::$imports,
    });
  };
  (@invariants $($parser:ident)+) => {
    // readers copy these parsers, bpaf asks every program to check its parser in a test
    #[test]
    fn parsers_keep_the_invariants() -> Result<(), bpaf::InvariantViolation> {
      $($parser::options().check_invariants()?;)+
      Ok(())
    }
  };
  (@tests $script:literal, $program:expr) => {
    #[test]
    fn all_the_test_cases() -> Result<(), crate::PageFailure> {
      crate::render_in_child(module_path!())
    }

    #[test]
    #[ignore = "runs in a child process with a fixed environment"]
    fn render() -> Result<(), crate::PageFailure> {
      docs2::render_page(&crate::page_of(module_path!(), $script), &$program).map_err(crate::PageFailure::from)
    }
  };
}

mod adjacent_argument;
mod adjacent_command;
mod adjacent_struct_0;
mod adjacent_struct_1;
mod adjacent_struct_3;
mod adjacent_struct_4;
mod any_literal;
mod any_simple;
mod any_switch;
mod appname;
mod argument;
mod boxed;
mod cargo_helper;
mod choice;
mod collect;
mod command;
mod command_enum;
mod complete;
mod compose_basic_argument;
mod compose_basic_choice;
mod compose_basic_many;
mod compose_basic_positional;
mod compose_basic_switch;
mod count;
mod custom_help_version;
mod custom_usage;
mod dd;
mod deb_fallback;
mod deb_fallback_with;
mod derive_basic;
mod derive_basic_commands;
mod derive_basic_custom_consumer;
mod derive_basic_custom_name;
mod derive_basic_enum;
mod derive_basic_intro;
mod derive_basic_nesting;
mod derive_basic_postpr;
mod derive_show_asm;
mod dis_fallback;
mod dis_fallback_with;
mod find;
mod flag;
mod format_fallback;
mod format_fallback_with;
mod group_help;
mod guard;
mod help;
mod hide;
mod hide_usage;
mod intro;
mod last;
mod many;
mod many_catch;
mod map;
mod named_arg_combine;
mod named_arg_derive;
mod numeric_prefix;
mod optional;
mod optional_catch;
mod parse;
mod positional;
mod positional_strict;
mod pure;
mod pure_with;
mod req_flag;
mod short_long_env;
mod simple_dynamic;
mod some;
mod some_catch;
mod switch;
mod switch_help;
mod to_options;
mod usage;
mod with_group_help;
mod with_usage;
mod xorg;

/// Pages never show the environment of whoever renders them.
#[cfg(test)]
mod environment {
  use strict_test_support::ensure_that;

  use crate::PageFailure;
  use crate::render_as;

  #[test]
  fn pages_are_not_rendered_for_another_user() -> Result<(), PageFailure> {
    let captured = render_as("hide::render", "somebody-else")?;
    ensure_that(captured, "the page refuses the environment of somebody else", |refused| {
      !refused.output.status.success() && String::from_utf8_lossy(&refused.output.stderr).contains("Environment(Some(\"somebody-else\"))")
    })
    .map(drop)
    .map_err(|failure| PageFailure::from(Box::new(failure)))
  }
}
