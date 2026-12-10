//! Completion of the workspace examples as real shells render it.

#[cfg(test)]
mod coreutils;
#[cfg(test)]
mod derive_show_asm;
#[cfg(test)]
mod shell_functions;
#[cfg(test)]
mod simple_dynamic;

use comptester::CompletionError;
use strict_test_support::ComparisonFailure;
use strict_test_support::ensure_eq;

/// Why a completion test failed.
#[derive(Debug, thiserror::Error)]
enum ScreenFailure {
  /// The shell could not be driven.
  #[error(transparent)]
  Shell(#[from] CompletionError),
  /// The shell drew something else; both screens are inside.
  #[error(transparent)]
  Screen(#[from] ComparisonFailure<String, String>),
}

/// Outcome of a completion test.
type ScreenCheck = Result<(), ScreenFailure>;

/// Require a captured screen to match `expected`.
fn ensure_screen(captured: Result<String, CompletionError>, expected: &str) -> ScreenCheck {
  ensure_eq(captured?, expected.to_owned(), "the shell renders the expected completion")
    .map(drop)
    .map_err(ScreenFailure::from)
}
