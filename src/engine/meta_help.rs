//! Help message generation.

use std::mem;

use super::buffer::Block;
use super::buffer::Doc;
use super::buffer::Style;
use super::error::InvariantViolation;
use super::info::Info;
use super::item::Item;
use super::item::ShortLong;
use super::meta::Meta;

/// Placeholder for a value
#[doc(hidden)]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Metavar(pub(super) &'static str);

/// Element of a help message
#[derive(Debug, Clone, Copy)]
pub(super) enum HelpItem<'a> {
  /// Extra line after an item, such as a default value
  DecorSuffix {
    /// Text to add
    help: &'a Doc,
    /// Section of the item it belongs to
    ty:   HiTy,
  },
  /// Start of a group with its own title
  GroupStart {
    /// Title
    help: &'a Doc,
    /// Section of the first item inside
    ty:   HiTy,
  },
  /// End of that group
  GroupEnd {
    /// Section of the first item inside
    ty: HiTy,
  },
  /// See [`Item::Any`]
  Any {
    /// Placeholder
    metavar:  &'a Doc,
    /// Shown along with named items
    anywhere: bool,
    /// Help message
    help:     Option<&'a Doc>,
  },
  /// See [`Item::Positional`]
  Positional {
    /// Placeholder
    metavar: Metavar,
    /// Help message
    help:    Option<&'a Doc>,
  },
  /// See [`Item::Command`]
  Command {
    /// Primary name
    name:  &'static str,
    /// Visible short alias
    short: Option<char>,
    /// Short help message
    help:  Option<&'a Doc>,
    /// Parser of the command
    meta:  &'a Meta,
    /// Documentation of the command
    #[cfg(feature = "docgen")]
    info:  &'a Info,
  },
  /// See [`Item::Flag`]
  Flag {
    /// Visible names
    name: ShortLong,
    /// Environment variable
    env:  Option<&'static str>,
    /// Help message
    help: Option<&'a Doc>,
  },
  /// See [`Item::Argument`]
  Argument {
    /// Visible names
    name:    ShortLong,
    /// Placeholder for the value
    metavar: Metavar,
    /// Environment variable
    env:     Option<&'static str>,
    /// Help message
    help:    Option<&'a Doc>,
  },
  /// Start of a block of adjacent items
  AdjacentStart {
    /// The whole block
    inner: &'a Meta,
    /// Section of the first item inside
    ty:    HiTy,
  },
  /// End of that block
  AdjacentStop {
    /// Section of the first item inside
    ty: HiTy,
  },
}

/// What tells two items of a help message apart
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Term<'a> {
  /// Placeholder of [`HelpItem::Any`]
  Any(&'a Doc),
  /// Placeholder of [`HelpItem::Positional`]
  Positional(Metavar),
  /// Name of [`HelpItem::Command`]
  Command(&'static str),
  /// Names of [`HelpItem::Flag`]
  Flag(ShortLong),
  /// Names and placeholder of [`HelpItem::Argument`]
  Argument(ShortLong, Metavar),
}

impl<'a> HelpItem<'a> {
  /// Term and help message, `None` for things that aren't items
  const fn described(&self) -> Option<(Term<'a>, Option<&'a Doc>)> {
    match *self {
      Self::Any {
        metavar,
        help,
        ..
      } => Some((Term::Any(metavar), help)),
      Self::Positional {
        metavar,
        help,
      } => Some((Term::Positional(metavar), help)),
      Self::Command {
        name,
        help,
        ..
      } => Some((Term::Command(name), help)),
      Self::Flag {
        name,
        help,
        ..
      } => Some((Term::Flag(name), help)),
      Self::Argument {
        name,
        metavar,
        help,
        ..
      } => Some((Term::Argument(name, metavar), help)),
      Self::GroupStart {
        ..
      }
      | Self::DecorSuffix {
        ..
      }
      | Self::GroupEnd {
        ..
      }
      | Self::AdjacentStart {
        ..
      }
      | Self::AdjacentStop {
        ..
      } => None,
    }
  }

  /// Is there something to say about the item?
  const fn has_help(&self) -> bool {
    match self.described() {
      Some((_, help)) => help.is_some(),
      None => matches!(*self, Self::GroupStart { .. } | Self::DecorSuffix { .. }),
    }
  }

  /// Adjacent headings nest independently of the surrounding help group.
  const fn next_depth(&self, depth: usize) -> usize {
    if matches!(*self, Self::AdjacentStart { .. }) {
      depth.saturating_add(1)
    } else if matches!(*self, Self::AdjacentStop { .. }) {
      depth.saturating_sub(1)
    } else {
      depth
    }
  }

  /// Section of the help message this belongs to
  const fn ty(&self) -> HiTy {
    match *self {
      Self::GroupStart {
        ty, ..
      }
      | Self::DecorSuffix {
        ty, ..
      }
      | Self::GroupEnd {
        ty,
      }
      | Self::AdjacentStart {
        ty, ..
      }
      | Self::AdjacentStop {
        ty,
      } => ty,
      Self::Any {
        anywhere: false, ..
      }
      | Self::Positional {
        ..
      } => HiTy::Positional,
      Self::Command {
        ..
      } => HiTy::Command,
      Self::Any {
        anywhere: true, ..
      }
      | Self::Flag {
        ..
      }
      | Self::Argument {
        ..
      } => HiTy::Flag,
    }
  }
}

/// A collection of all the help items separated into flags, positionals and commands
///
/// Items are stored as references and can be trivially copied
#[derive(Default, Debug)]
pub(super) struct HelpItems<'a> {
  /// Items in the order they are defined
  pub(super) items: Vec<HelpItem<'a>>,
}

/// Section of a help message
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum HiTy {
  /// Available options
  Flag,
  /// Available commands
  Command,
  /// Available positional items
  Positional,
}

impl<'a> HelpItems<'a> {
  /// The heading already shows the full syntax. Keep only explanatory rows beneath it,
  /// including when the block belongs to a group with its own title.
  fn retain_details(&mut self) {
    let mut depth = 0_usize;
    self.items.retain(|element| {
      let previous = depth;
      depth = element.next_depth(depth);
      previous != depth || depth == 0 || element.has_help()
    });
  }

  /// After titled groups have been taken out, an adjacent block belongs to the
  /// section of its first item, including any nested blocks.
  fn items_of_ty(&self, target: HiTy) -> Vec<HelpItem<'a>> {
    let mut section = target;
    let mut depth = 0_usize;
    let mut items = Vec::new();
    for &element in &self.items {
      if depth == 0 {
        section = element.ty();
      }
      if section == target {
        items.push(element);
      }
      depth = element.next_depth(depth);
    }
    items
  }

  /// Recursively classify contents of the Meta
  pub(super) fn append_meta(&mut self, meta: &'a Meta) {
    self.append(meta, false);
  }

  /// Recursively classify contents of the Meta, groups inside of a group don't get their own title
  fn append(&mut self, meta: &'a Meta, in_group: bool) {
    match *meta {
      Meta::And(ref metas) | Meta::Or(ref metas) => {
        for inner in metas {
          self.append(inner, in_group);
        }
      }
      Meta::Adjacent(ref inner) => {
        if let Some(ty) = front_ty(inner) {
          self.items.push(HelpItem::AdjacentStart {
            inner,
            ty,
          });
          self.append(inner, in_group);
          self.items.push(HelpItem::AdjacentStop {
            ty,
          });
        }
      }
      Meta::CustomUsage(ref inner, _)
      | Meta::Required(ref inner)
      | Meta::Optional(ref inner)
      | Meta::Many(ref inner)
      | Meta::Strict(ref inner) => self.append(inner, in_group),
      Meta::Item(ref primitive) => {
        if !matches!(**primitive, Item::Positional {
          help: None,
          ..
        }) {
          self.items.push(HelpItem::from(&**primitive));
        }
      }
      Meta::Subsection(ref inner, _) if in_group => self.append(inner, true),
      Meta::Subsection(ref inner, ref help) => {
        if let Some(ty) = front_ty(inner) {
          self.items.push(HelpItem::GroupStart {
            help,
            ty,
          });
          self.append(inner, true);
          self.items.push(HelpItem::GroupEnd {
            ty,
          });
        }
      }
      Meta::Suffix(ref inner, ref help) => {
        if let Some(ty) = front_ty(inner) {
          self.append(inner, in_group);
          self.items.push(HelpItem::DecorSuffix {
            help,
            ty,
          });
        }
      }
      Meta::Skip => {}
    }
  }

  /// Take the first group out, including both of its ends
  fn take_group(&mut self) -> Option<Vec<HelpItem<'a>>> {
    let start = self
      .items
      .iter()
      .position(|primitive| matches!(*primitive, HelpItem::GroupStart { .. }))?;
    let mut in_group = false;
    let mut group = Vec::new();
    let mut ix = 0_usize;
    self.items.retain(|primitive| {
      in_group |= ix == start;
      ix = ix.saturating_add(1);
      let keep = !in_group;
      if in_group {
        group.push(*primitive);
        in_group = !matches!(*primitive, HelpItem::GroupEnd { .. });
      }
      keep
    });
    Some(group)
  }
}

/// Section of the first item, if there are any
fn front_ty(meta: &Meta) -> Option<HiTy> {
  match *meta {
    Meta::And(ref metas) | Meta::Or(ref metas) => metas.iter().find_map(front_ty),
    Meta::Optional(ref inner)
    | Meta::Required(ref inner)
    | Meta::Adjacent(ref inner)
    | Meta::Many(ref inner)
    | Meta::Subsection(ref inner, _)
    | Meta::Suffix(ref inner, _)
    | Meta::Strict(ref inner)
    | Meta::CustomUsage(ref inner, _) => front_ty(inner),
    Meta::Item(ref primitive) => Some(HelpItem::from(&**primitive).ty()),
    Meta::Skip => None,
  }
}

impl<'a> From<&'a Item> for HelpItem<'a> {
  fn from(primitive: &'a Item) -> Self {
    match *primitive {
      Item::Positional {
        metavar,
        ref help,
      } => Self::Positional {
        metavar,
        help: help.as_ref(),
      },
      Item::Command {
        name,
        short,
        ref help,
        ref meta,
        #[cfg(feature = "docgen")]
          info: ref documentation,
        ..
      } => Self::Command {
        name,
        short,
        help: help.as_ref(),
        meta,
        #[cfg(feature = "docgen")]
        info: documentation,
      },
      Item::Flag {
        name,
        env,
        ref help,
        ..
      } => Self::Flag {
        name,
        env,
        help: help.as_ref(),
      },
      Item::Argument {
        name,
        metavar,
        env,
        ref help,
        ..
      } => Self::Argument {
        name,
        metavar,
        env,
        help: help.as_ref(),
      },
      Item::Any {
        ref metavar,
        anywhere,
        ref help,
      } => Self::Any {
        metavar,
        anywhere,
        help: help.as_ref(),
      },
    }
  }
}

/// Render descriptions and syntax after grouping and deduplicating help items.
struct HelpWriter<'a> {
  /// Destination for the current section.
  doc: &'a mut Doc,
}

impl HelpWriter<'_> {
  /// Write a term with an optional help message
  fn described(&mut self, help: Option<&Doc>, term: impl FnOnce(&mut Doc)) {
    self.doc.block(Block::ItemTerm, term);
    if let Some(text) = help {
      self.doc.block(Block::ItemBody, |body| body.doc(text));
    }
  }

  /// Name the variable without reading its value or disclosing whether it is set.
  fn environment(&mut self, name: &str, has_help: bool) {
    if has_help {
      self.doc.block(Block::ItemTerm, |_term| {});
    }
    self.doc.block(Block::ItemBody, |body| {
      body.text("[env: ");
      body.text(name);
      body.text("]");
    });
  }

  /// Write a single element
  fn write_help_item(&mut self, element: &HelpItem<'_>) {
    match *element {
      // groups are written as a whole
      HelpItem::GroupStart {
        ..
      }
      | HelpItem::GroupEnd {
        ..
      } => {}
      HelpItem::DecorSuffix {
        help, ..
      } => self.described(Some(help), |_term| {}),
      HelpItem::Any {
        metavar,
        help,
        ..
      } => self.described(help, |term| term.doc(metavar)),
      HelpItem::Positional {
        metavar,
        help,
      } => self.described(help, |term| term.metavar(metavar)),
      HelpItem::Command {
        name,
        short,
        help,
        ..
      } => self.described(help, |term| {
        term.literal(name);
        if let Some(alias) = short {
          term.text(", ");
          term.write_char(alias, Style::Literal);
        }
      }),
      HelpItem::Flag {
        name,
        env,
        help,
      } => {
        self.described(help, |term| write_names(term, &name));
        if let Some(variable) = env {
          self.environment(variable, help.is_some());
        }
      }
      HelpItem::Argument {
        name,
        metavar,
        env,
        help,
      } => {
        self.described(help, |term| {
          write_names(term, &name);
          term.text("=");
          term.metavar(metavar);
        });
        if let Some(variable) = env {
          self.environment(variable, help.is_some());
        }
      }
      HelpItem::AdjacentStart {
        inner, ..
      } => self.doc.block(Block::Section4, |section| section.write_meta(inner, true)),
      HelpItem::AdjacentStop {
        ..
      } => self.doc.block(Block::Paragraph, |_blank| {}),
    }
  }

  /// Write a list of elements under a title
  fn section(&mut self, title: impl FnOnce(&mut Doc), elements: &[HelpItem<'_>]) {
    self.doc.block(Block::Paragraph, |section| {
      section.block(Block::Section2, title);
      section.block(Block::DefinitionList, |doc| {
        HelpWriter {
          doc,
        }
        .list(elements);
      });
    });
  }

  /// Write one copy of each described item and its suffixes.
  fn list(&mut self, elements: &[HelpItem<'_>]) {
    for element in without_repeats(elements) {
      self.write_help_item(element);
    }
  }
}

/// Skip repeated items along with their suffixes
#[allow(
  clippy::single_call_fn,
  reason = "an item can show up in several branches of a parser, deciding which copy stays is not a matter of rendering"
)]
fn without_repeats<'a, 'b>(elements: &'b [HelpItem<'a>]) -> Vec<&'b HelpItem<'a>> {
  let mut seen = Vec::new();
  let mut keep = false;
  let is_visible = |element: &&HelpItem<'a>| {
    if let Some(described) = element.described() {
      keep = !seen.contains(&described);
      seen.push(described);
      keep
    } else if matches!(**element, HelpItem::DecorSuffix { .. }) {
      mem::take(&mut keep)
    } else {
      keep = true;
      true
    }
  };
  elements.iter().filter(is_visible).collect()
}

/// Write both names of a flag or an argument, long names are aligned
fn write_names(doc: &mut Doc, name: &ShortLong) {
  if let Some(short) = name.as_short() {
    doc.write_char('-', Style::Literal);
    doc.write_char(short, Style::Literal);
  }
  match *name {
    ShortLong::Short(_) => {}
    ShortLong::Long(long) => {
      doc.literal("    --");
      doc.literal(long);
    }
    ShortLong::Both(_, long) => {
      doc.text(", ");
      doc.literal("--");
      doc.literal(long);
    }
  }
}

/// Write all the items of a help message, groups with their own title go first
#[allow(
  clippy::single_call_fn,
  reason = "documentation of every command is built from the same sections as a help message once `docgen` is enabled"
)]
pub(super) fn write_help_items(doc: &mut Doc, mut items: HelpItems<'_>) {
  let mut writer = HelpWriter {
    doc,
  };
  items.retain_details();
  while let Some(group) = items.take_group() {
    let title = group.iter().find_map(|element| {
      if let HelpItem::GroupStart {
        help, ..
      } = *element
      {
        Some(help)
      } else {
        None
      }
    });
    writer.section(
      |header| {
        if let Some(help) = title {
          header.em_doc(help);
        }
      },
      &group,
    );
  }

  for (ty, title) in [
    (HiTy::Positional, "Available positional items:"),
    (HiTy::Flag, "Available options:"),
    (HiTy::Command, "Available commands:"),
  ] {
    let elements = items.items_of_ty(ty);
    if !elements.is_empty() {
      writer.section(|header| header.emphasis(title), &elements);
    }
  }
}

/// Generate a help message for a parser or explain what's wrong with the parser
#[allow(
  clippy::single_call_fn,
  reason = "the order of description, usage, header, items and footer is the layout of a help message, parsing only decides when to show \
            it"
)]
pub(super) fn render_help(path: &[String], documentation: &Info, meta: &Meta) -> Result<Doc, InvariantViolation> {
  InvariantViolation::check(meta)?;
  let mut doc = Doc::default();

  if let Some(ref descr) = documentation.descr {
    doc.block(Block::Paragraph, |block| block.doc(descr));
  }

  doc.block(Block::Paragraph, |block| {
    if let Some(ref usage) = documentation.usage {
      block.doc(usage);
    } else {
      block.emphasis("Usage");
      block.text(": ");
      block.block(Block::Mono, |mono| {
        mono.write_path(path);
        mono.write_meta(meta, true);
      });
    }
  });

  if let Some(ref header) = documentation.header {
    doc.block(Block::Paragraph, |block| block.doc(header));
  }

  let help_meta = documentation.help_meta();
  let mut items = HelpItems::default();
  items.append_meta(meta);
  items.append_meta(&help_meta);
  write_help_items(&mut doc, items);

  if let Some(ref footer) = documentation.footer {
    doc.block(Block::Paragraph, |block| block.doc(footer));
  }
  Ok(doc)
}
