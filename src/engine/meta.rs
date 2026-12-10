//! Structure of a parser: what it consumes and how the parts are combined.

use std::mem;

use super::buffer::Doc;
use super::item::Item;

/// Structure of a parser
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub enum Meta {
  /// All arguments listed in a vector must be present
  And(Vec<Self>),
  /// One of arguments listed in a vector must be present
  Or(Vec<Self>),
  /// Arguments are optional and encased in [] when rendered
  Optional(Box<Self>),
  /// Arguments are requred and encased in () when rendered
  Required(Box<Self>),
  /// Argumens are required to be adjacent to each other
  Adjacent(Box<Self>),
  /// Primitive argument as described
  Item(Box<Item>),
  /// Accepts multiple arguments
  Many(Box<Self>),
  /// Arguments form a subsection with buffer being it's header
  ///
  /// whole set of arguments go into the same section as the first one
  Subsection(Box<Self>, Box<Doc>),
  /// Buffer is rendered after
  Suffix(Box<Self>, Box<Doc>),
  /// This item is not rendered in the help message
  #[default]
  Skip,
  /// Buffer replaces the arguments in a usage line, an empty one hides them
  CustomUsage(Box<Self>, Box<Doc>),
  /// this meta must be prefixed with -- in unsage group
  Strict(Box<Self>),
}

/// Progress of moving `--` in front of strictly positional items
///
/// `Meta::Strict` should bubble up to one of 3 places:
/// - top level
/// - one of "and" elements
/// - one of "or" elements
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum StrictNorm {
  /// starting at the top and looking for Strict inside
  Pull,
  /// Found one, it needs a place
  Push,
  /// Already accounted for one, can strip the rest
  Strip,
}

/// Replace a collection that doesn't combine anything with its only element or with nothing
fn collapse(metas: &mut Vec<Meta>) -> Option<Meta> {
  match metas.len() {
    0 => Some(Meta::Skip),
    1 => metas.pop(),
    _ => None,
  }
}

/// Place `--` found inside of a collection element in front of that element
fn place_strict(meta: &mut Meta, outer: &mut StrictNorm, inner: StrictNorm) {
  match (*outer, inner) {
    (_, StrictNorm::Pull) | (StrictNorm::Strip, _) => {}
    (StrictNorm::Pull, StrictNorm::Push) => {
      *meta = Meta::Strict(Box::new(mem::take(meta)));
      *outer = StrictNorm::Strip;
    }
    (StrictNorm::Pull | StrictNorm::Push, StrictNorm::Push | StrictNorm::Strip) => *outer = inner,
  }
}

impl Meta {
  /// Used by normalization function to collapse duplicated commands.
  /// It seems to be fine to strip section information but not anything else
  fn is_command(&self) -> bool {
    if let Self::Item(ref primitive) = *self {
      matches!(**primitive, Item::Command { .. })
    } else if let Self::Subsection(ref inner, _) = *self {
      inner.is_command()
    } else {
      false
    }
  }

  /// Find a named item that follows a positional item or a command, including the ones inside of
  /// commands
  pub(super) fn misplaced_item(&self) -> Option<&Item> {
    self.check_positions(&mut false).err()
  }

  /// Fail with a misplaced item, `after_positional` tracks if there were positional items already
  fn check_positions(&self, after_positional: &mut bool) -> Result<(), &Item> {
    match *self {
      Self::And(ref metas) => metas.iter().try_for_each(|meta| meta.check_positions(after_positional)),
      Self::Or(ref metas) => {
        let before = *after_positional;
        for meta in metas {
          let mut branch = before;
          meta.check_positions(&mut branch)?;
          *after_positional |= branch;
        }
        Ok(())
      }
      Self::Item(ref primitive) => {
        if *after_positional && !primitive.is_pos() {
          return Err(primitive);
        }
        *after_positional = primitive.is_pos();
        if let Item::Command {
          ref meta, ..
        } = **primitive
        {
          meta.check_positions(&mut false)?;
        }
        Ok(())
      }
      Self::Adjacent(ref inner) => match inner.first_item() {
        Some(first) if first.is_pos() => inner.check_positions(after_positional),
        Some(_) => inner.check_positions(&mut false),
        None => Ok(()),
      },
      Self::Optional(ref inner)
      | Self::Required(ref inner)
      | Self::Many(ref inner)
      | Self::CustomUsage(ref inner, _)
      | Self::Subsection(ref inner, _)
      | Self::Strict(ref inner)
      | Self::Suffix(ref inner, _) => inner.check_positions(after_positional),
      Self::Skip => Ok(()),
    }
  }

  /// Simplify the structure for rendering it in a usage line or in a list of items
  pub(super) fn normalized(&self, for_usage: bool) -> Self {
    let mut normalized = self.clone();
    let mut norm = StrictNorm::Pull;
    normalized.normalize(for_usage, &mut norm);
    // stip outer () around meta unless inner
    if let Self::Required(inner) = normalized {
      normalized = *inner;
    }
    if matches!(normalized, Self::Or(_)) {
      normalized = Self::Required(Box::new(normalized));
    }
    if norm == StrictNorm::Push {
      normalized = Self::Strict(Box::new(normalized));
    }
    normalized
  }

  /// Used by adjacent parsers since it inherits behavior of the front item
  pub(super) fn first_item(&self) -> Option<&Item> {
    match *self {
      Self::And(ref metas) => metas.first()?.first_item(),
      Self::Item(ref primitive) => Some(primitive),
      Self::Skip | Self::Or(_) => None,
      Self::Optional(ref inner)
      | Self::Strict(ref inner)
      | Self::Required(ref inner)
      | Self::Adjacent(ref inner)
      | Self::Many(ref inner)
      | Self::Subsection(ref inner, _)
      | Self::Suffix(ref inner, _)
      | Self::CustomUsage(ref inner, _) => inner.first_item(),
    }
  }

  /// Normalize meta info for display as usage. Required propagates outwards
  fn normalize(&mut self, for_usage: bool, norm: &mut StrictNorm) {
    match *self {
      Self::And(ref mut metas) => {
        // only the first strict item gets `--`, the ones after it are strict as well
        let mut current = *norm;
        for meta in metas.iter_mut() {
          let mut inner = current;
          meta.normalize(for_usage, &mut inner);
          place_strict(meta, &mut current, inner);
        }
        metas.retain(|meta| !matches!(*meta, Self::Skip));
        if let Some(replacement) = collapse(metas) {
          *self = replacement;
        }
      }
      // or should have either () or [] around it
      Self::Or(ref mut metas) => {
        // branches are independent, each one gets its own `--`
        let before = *norm;
        for meta in metas.iter_mut() {
          let mut inner = before;
          meta.normalize(for_usage, &mut inner);
          place_strict(meta, norm, inner);
        }
        metas.retain(|meta| !matches!(*meta, Self::Skip));
        // drop all the commands apart from the first one
        let mut saw_command = false;
        metas.retain(|meta| !meta.is_command() || !mem::replace(&mut saw_command, true));
        *self = collapse(metas).unwrap_or_else(|| Self::Required(Box::new(Self::Or(mem::take(metas)))));
      }
      Self::Optional(ref mut inner) => {
        inner.normalize(for_usage, norm);
        *self = mem::take(&mut **inner).into_optional();
      }
      Self::Required(ref mut inner) => {
        inner.normalize(for_usage, norm);
        // keep () around composite parsers and strip them elsewhere
        if !matches!(**inner, Self::And(_) | Self::Or(_)) {
          *self = mem::take(&mut **inner);
        }
      }
      Self::Many(ref mut inner) => {
        inner.normalize(for_usage, norm);
        if matches!(**inner, Self::Skip) {
          *self = Self::Skip;
        }
      }
      Self::Adjacent(ref mut inner) | Self::Subsection(ref mut inner, _) | Self::Suffix(ref mut inner, _) => {
        inner.normalize(for_usage, norm);
        *self = mem::take(&mut **inner);
      }
      Self::Item(ref mut primitive) => primitive.normalize(for_usage),
      // nothing to do with skip, it just bubbles upwards
      Self::Skip => {}
      Self::CustomUsage(ref mut inner, ref usage) => {
        inner.normalize(for_usage, norm);
        // strip CustomUsage if we are not in usage so writer can simply render it
        if !for_usage {
          *self = mem::take(&mut **inner);
        } else if usage.is_empty() {
          *self = Self::Skip;
        } else {
          // usage replaces the arguments
        }
      }
      Self::Strict(ref mut inner) => {
        inner.normalize(for_usage, norm);
        if *norm == StrictNorm::Pull {
          *norm = StrictNorm::Push;
        }
        *self = mem::take(&mut **inner);
      }
    }
  }

  /// Make normalized meta optional
  fn into_optional(self) -> Self {
    match self {
      // Optional(Skip) => Skip
      Self::Skip => Self::Skip,
      // Optional(Required(m)) => Optional(m)
      // Optional(Optional(m)) => Optional(m)
      Self::Required(inner) | Self::Optional(inner) => Self::Optional(inner),
      // Optional(Many(Required(m))) => Many(Optional(m))
      Self::Many(many) if matches!(*many, Self::Required(_)) => Self::Many(Box::new(many.into_optional())),
      Self::And(_)
      | Self::Or(_)
      | Self::Adjacent(_)
      | Self::Item(_)
      | Self::Many(_)
      | Self::Subsection(..)
      | Self::Suffix(..)
      | Self::CustomUsage(..)
      | Self::Strict(_) => Self::Optional(Box::new(self)),
    }
  }

  /// Split into alternatives
  fn into_alternatives(self) -> Vec<Self> {
    if let Self::Or(metas) = self {
      metas
    } else if matches!(self, Self::Skip) {
      Vec::new()
    } else {
      vec![self]
    }
  }

  /// Combine two alternatives
  pub(super) fn or(self, other: Self) -> Self {
    let mut alternatives = self.into_alternatives();
    alternatives.extend(other.into_alternatives());
    collapse(&mut alternatives).unwrap_or(Self::Or(alternatives))
  }

  /// collect different kinds of short names for disambiguation
  pub(super) fn collect_shorts(&self, flags: &mut Vec<char>, args: &mut Vec<char>) {
    match *self {
      Self::And(ref metas) | Self::Or(ref metas) => {
        for meta in metas {
          meta.collect_shorts(flags, args);
        }
      }
      Self::Item(ref primitive) => match **primitive {
        Item::Any {
          ..
        }
        | Item::Positional {
          ..
        } => {}
        Item::Command {
          ref meta, ..
        } => meta.collect_shorts(flags, args),
        Item::Flag {
          ref shorts, ..
        } => flags.extend(shorts),
        Item::Argument {
          ref shorts, ..
        } => args.extend(shorts),
      },
      Self::CustomUsage(ref inner, _)
      | Self::Required(ref inner)
      | Self::Optional(ref inner)
      | Self::Adjacent(ref inner)
      | Self::Subsection(ref inner, _)
      | Self::Suffix(ref inner, _)
      | Self::Many(ref inner) => inner.collect_shorts(flags, args),
      Self::Skip | Self::Strict(_) => {}
    }
  }
}

impl From<Item> for Meta {
  fn from(primitive: Item) -> Self {
    Self::Item(Box::new(primitive))
  }
}
