//! Completion suggestions and things that can go wrong with them

use std::collections::BTreeSet;
use std::io;
use std::process::Command;

use crate::metadata::MetadataError;

/// Values to suggest with optional descriptions
pub type Suggestions = Vec<(String, Option<String>)>;

/// Why there's nothing to suggest
#[derive(Debug, thiserror::Error)]
pub enum SuggestError {
  /// Cargo can't describe the workspace
  #[error(transparent)]
  Metadata(#[from] MetadataError),
  /// Child process can't start
  #[error(transparent)]
  Io(#[from] io::Error),
  /// Child process fails, contains everything it has to say about it
  #[error("{0}")]
  Child(String),
}

impl SuggestError {
  /// Shell shows only suggestions, so make it one of those
  #[must_use]
  pub fn explain(&self) -> Suggestions {
    let message = self.to_string();
    vec![("<ERROR>".to_owned(), message.lines().next().map(str::to_owned))]
  }
}

/// Run a command and get everything it prints
///
/// # Errors
///
/// Fails if command can't start or doesn't succeed
pub fn child_output(command: &mut Command) -> Result<String, SuggestError> {
  let output = command.output()?;
  if output.status.success() {
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
  } else {
    Err(SuggestError::Child(String::from_utf8_lossy(&output.stderr).into_owned()))
  }
}

/// Fill in completion suggestions for all the previous inputs and all the available items
///
/// Considers last item of inputs as one being currently completed and matches
/// it as prefix, all other items - as already completed, so it uses an exact match
pub fn suggest_available<'a, S: AsRef<str>>(inputs: &[S], available: impl Iterator<Item = &'a str>) -> Suggestions {
  let (active, complete) = inputs.split_last().map_or(("", BTreeSet::new()), |(last, rest)| {
    (last.as_ref(), rest.iter().map(AsRef::as_ref).collect())
  });
  available
    .filter(|name| name.starts_with(active) && !complete.contains(name))
    .map(|name| (name.to_owned(), None))
    .collect()
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::SuggestError;
  use super::Suggestions;
  use super::suggest_available;

  /// Result of comparing suggestions.
  type SuggestionsCheck = Result<(), ComparisonFailure<Suggestions, Suggestions>>;

  /// Require those suggestions out of three available names.
  fn suggests(inputs: &[&str], expected: &[&str]) -> SuggestionsCheck {
    let names = expected.iter().map(|name| ((*name).to_owned(), None)).collect();
    let available = ["alpha", "beta", "banana"].into_iter();
    ensure_eq(suggest_available(inputs, available), names, "suggestions match the input").map(drop)
  }

  #[test]
  fn everything_is_available_without_input() -> SuggestionsCheck {
    suggests(&[], &["alpha", "beta", "banana"])
  }

  #[test]
  fn last_input_is_a_prefix() -> SuggestionsCheck {
    suggests(&["b"], &["beta", "banana"])?;
    suggests(&["x"], &[])
  }

  #[test]
  fn complete_names_are_not_repeated() -> SuggestionsCheck {
    suggests(&["beta", "b"], &["banana"])?;
    // the last one is still being typed
    suggests(&["beta"], &["beta"])
  }

  #[test]
  fn errors_are_shown_as_a_suggestion() -> SuggestionsCheck {
    let error = SuggestError::Child("error: no network\nmore details".to_owned());
    let expected = vec![("<ERROR>".to_owned(), Some("error: no network".to_owned()))];
    ensure_eq(error.explain(), expected, "the first line fits in a list").map(drop)
  }
}
