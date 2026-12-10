//! "Did you mean" suggestions.

use std::iter;
use std::mem;

use super::arg::Arg;
use super::args::State;
use super::item::ShortLong;
use super::meta::Meta;
use super::meta_help::HelpItem;
use super::meta_help::HelpItems;

/// Name to suggest
#[derive(Debug, Copy, Clone)]
pub(super) enum Variant {
  /// Primary name of a command
  CommandLong(&'static str),
  /// Names of a flag or an argument
  Flag(ShortLong),
}

/// Possible fix for a typo
#[derive(Debug, Copy, Clone)]
pub(super) enum Suggestion {
  /// There's a similar name
  Variant(Variant),
  /// expected --foo, actual -foo
  MissingDash(&'static str),
  /// expected -f, actual --f
  ExtraDash(char),
  /// The name belongs to this command
  Nested(&'static str, Variant),
}

/// Looks for potential typos
pub(super) fn suggest(args: &State, meta: &Meta) -> Option<(usize, Suggestion)> {
  let (ix, arg) = args.items_iter().next()?;

  // suggesting typos for parts of group of short names (-vvv, typo in third v) would be strange
  // don't try to suggest fixes for typos in strictly positional items
  if arg.os_str().is_empty() || matches!(*arg, Arg::PosWord(_)) {
    return None;
  }
  // it also should be a printable name
  let actual = arg.to_string();

  // all the help items one level deep
  let mut available = HelpItems::default();
  available.append_meta(meta);

  // while scanning keep the closest match
  let mut best = Candidate::default();
  let mut nested = None;
  for element in &available.items {
    if let HelpItem::Command {
      name,
      meta: inner,
      ..
    } = *element
    {
      // command can result in 2 types of suggestions:
      // - typo in a short or a long name
      // - there is a nested command that matches perfectly - try using that
      best.improve(&actual, name, &Variant::CommandLong(name));
      nested = exact_match(&actual, inner)
        .map(|variant| Suggestion::Nested(name, variant))
        .or(nested);
    }
    let Some(name) = flag_name(element) else {
      continue;
    };
    if let Some(long) = name.as_long() {
      best.improve(&actual, &format!("--{long}"), &Variant::Flag(name));
    }
    if let Some(short) = name.as_short()
      && actual.strip_prefix("--").and_then(|typed| typed.strip_prefix(short)) == Some("")
    {
      return Some((ix, Suggestion::ExtraDash(short)));
    }
  }

  if let Some(suggestion) = nested {
    return Some((ix, suggestion));
  }
  let variant = best.variant?;
  // handle missing single dash typos separately
  if let Variant::Flag(name) = variant
    && let Some(long) = name.as_long()
    && actual.strip_prefix('-') == Some(long)
  {
    return Some((ix, Suggestion::MissingDash(long)));
  }
  Some((ix, Suggestion::Variant(variant)))
}

/// Names of a flag or an argument
const fn flag_name(element: &HelpItem<'_>) -> Option<ShortLong> {
  if let HelpItem::Flag {
    name, ..
  }
  | HelpItem::Argument {
    name, ..
  } = *element
  {
    Some(name)
  } else {
    None
  }
}

/// scan items inside of a command and look for exact matches only
#[allow(
  clippy::single_call_fn,
  reason = "a command's own items are compared for equality and never for similarity, unlike the ones outside of it"
)]
fn exact_match(actual: &str, meta: &Meta) -> Option<Variant> {
  let mut available = HelpItems::default();
  available.append_meta(meta);
  available.items.iter().rev().find_map(|element| {
    if let HelpItem::Command {
      name, ..
    } = *element
    {
      return (name == actual).then_some(Variant::CommandLong(name));
    }
    flag_name(element).filter(|name| name.matches(actual)).map(Variant::Flag)
  })
}

/// The most similar name so far
#[derive(Debug, Default)]
struct Candidate {
  /// Number of typos
  distance: Option<usize>,
  /// The name itself
  variant:  Option<Variant>,
}

impl Candidate {
  /// Switch to a different name if it is more similar, names with too many differences don't count
  fn improve(&mut self, actual: &str, name: &str, variant: &Variant) {
    let Some(distance) = damerau_levenshtein(actual, name) else {
      return;
    };
    if (1..4).contains(&distance) && self.distance.is_none_or(|best| distance < best) {
      self.distance = Some(distance);
      self.variant = Some(*variant);
    }
  }
}

/// Damerau-Levenshtein distance function
///
/// returns `None` if there's no common characters at all mostly to avoid
/// confusing error messages - "you typed 'foo', maybe you ment 'bar'" where
/// 'foo' and 'bar' don't have anything in common
#[allow(
  clippy::single_call_fn,
  reason = "a textbook algorithm with its own tests, the caller only decides how many differences are too many"
)]
fn damerau_levenshtein(actual: &str, expected: &str) -> Option<usize> {
  let target = expected.chars().collect::<Vec<_>>();
  // distances between prefixes of `expected` and `actual` without the last one and two characters
  let mut above = (0..=target.len()).collect::<Vec<_>>();
  let mut above_twice = Vec::new();
  let mut previous = None;
  let mut length = 0_usize;
  for letter in actual.chars() {
    length = length.saturating_add(1);
    let mut row = vec![length];
    let mut left = length;
    let neighbors = above.iter().zip(above.iter().skip(1)).zip(&target);
    let swaps = iter::once(None)
      .chain(above_twice.iter().zip(&target).map(Some))
      .chain(iter::repeat(None));
    for (((&diagonal, &up), &wanted), swap) in neighbors.zip(swaps) {
      let replaced = usize::saturating_add(diagonal, usize::from(letter != wanted));
      let mut best = usize::min(up, left).saturating_add(1).min(replaced);
      // the last two characters are in a different order
      if let Some((before, wanted_before)) = swap
        && *wanted_before == letter
        && previous == Some(wanted)
      {
        best = best.min(usize::saturating_add(*before, 1));
      }
      row.push(best);
      left = best;
    }
    above_twice = mem::replace(&mut above, row);
    previous = Some(letter);
  }
  above.pop().filter(|distance| *distance < length.min(target.len()))
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::damerau_levenshtein;

  /// Outcome of comparing distances.
  type DistanceCheck = Result<(), ComparisonFailure<Option<usize>, Option<usize>>>;

  #[test]
  fn counts_typos() -> DistanceCheck {
    for (actual, expected, distance) in [
      ("--verbose", "--verbose", 0),
      ("--verbos", "--verbose", 1),
      ("--verbbose", "--verbose", 1),
      ("--vernose", "--verbose", 1),
      ("--evrbose", "--verbose", 1),
      ("--evrbsoe", "--verbose", 2),
    ] {
      ensure_eq(
        damerau_levenshtein(actual, expected),
        Some(distance),
        "every edit and every swap of neighbors counts once",
      )
      .map(drop)?;
    }
    Ok(())
  }

  #[test]
  fn ignores_names_with_nothing_in_common() -> DistanceCheck {
    for (actual, expected) in [("foo", "bar"), ("a", "b"), ("", "name"), ("name", "")] {
      ensure_eq(damerau_levenshtein(actual, expected), None, "there's nothing in common").map(drop)?;
    }
    Ok(())
  }
}
