//! Completion generation.
// completion:
// static: flag names, command names
// dynamic: argument values, positional item values
//
// for static when running collect any parser that fails
//
// OR: combine completions
// AND: usual logic without shortcircuits
//
// for static completion it's enough to collect items
// for argument completion - only one argument(Comp::Meta) should be active at once
//
// for rendering prefer longer version of names
//
// complete short names to long names if possible

use std::fmt;
use std::mem;

use super::arg::Arg;
use super::args::State;
use super::buffer::Doc;
use super::complete_shell::ShellComp;
use super::complete_shell::render_bash;
use super::complete_shell::render_elvish;
use super::complete_shell::render_fish;
use super::complete_shell::render_test;
use super::complete_shell::render_zsh;
use super::error::ParseFailure;
use super::item::ShortLong;
use super::params::Named;

/// Completions collected while running a parser
#[derive(Clone, Debug)]
pub(super) struct Complete {
  /// completions accumulated so far
  comps:      Vec<Comp>,
  /// Output format
  output_rev: usize,

  /// don't try to suggest any more positional items after there's a positional item failure
  /// or parsing in progress
  pub(super) no_pos_ahead: bool,
}

/// Information shared by all the completions
#[derive(Clone, Debug)]
pub(super) struct CompExtra {
  /// Used by `complete_gen` to separate commands from each other
  depth: usize,

  /// Render this option in a group along with all other items with the same name
  pub(super) group: Option<String>,

  /// help message attached to a completion item
  pub(super) help: Option<String>,
}

impl CompExtra {
  /// Use a help message as a description
  fn described(depth: usize, help: Option<&Doc>) -> Self {
    Self {
      depth,
      group: None,
      help: help.and_then(Doc::to_completion),
    }
  }
}

/// Possible completion
#[derive(Clone, Debug)]
pub(super) struct Comp {
  /// What to suggest
  kind:  CompKind,
  /// Where it comes from and how to describe it
  extra: CompExtra,
}

/// Different things to suggest
#[derive(Clone, Debug)]
enum CompKind {
  /// short or long flag
  Flag(ShortLong),

  /// argument + metadata
  Argument(ShortLong, &'static str),

  /// command name
  Command {
    /// Primary name
    name:  &'static str,
    /// Visible short alias
    short: Option<char>,
  },

  /// comes from completed values, part of "dynamic" completion
  Value {
    /// Text to insert
    body:        String,
    /// values from arguments (say -p=SPEC and user already typed "-p b"
    /// should suppress all other options except for metavaraiables?
    is_argument: bool,
  },

  /// Placeholder for a value, nothing to insert
  Metavariable {
    /// Placeholder
    meta:        &'static str,
    /// AKA not positional
    is_argument: bool,
  },

  /// Let the shell complete it
  Shell {
    /// Completion to use
    script:      ShellComp,
    /// AKA not positional
    is_argument: bool,
  },
}

impl Comp {
  /// completer needs to replace meta placeholder with actual values - uses this
  ///
  /// value indicates if it's an argument or a positional meta
  pub(super) const fn is_metavar(&self) -> Option<bool> {
    if let CompKind::Metavariable {
      is_argument, ..
    } = self.kind
    {
      Some(is_argument)
    } else {
      None
    }
  }

  /// this completion should suppress anything else that is not a value
  const fn only_value(&self) -> bool {
    match self.kind {
      CompKind::Flag(_)
      | CompKind::Argument(..)
      | CompKind::Command {
        ..
      } => false,
      CompKind::Metavariable {
        is_argument, ..
      }
      | CompKind::Value {
        is_argument, ..
      }
      | CompKind::Shell {
        is_argument, ..
      } => is_argument,
    }
  }

  /// Can this go after `--`?
  const fn is_pos(&self) -> bool {
    match self.kind {
      CompKind::Flag(_)
      | CompKind::Argument(..)
      | CompKind::Command {
        ..
      } => false,
      CompKind::Value {
        is_argument, ..
      } => !is_argument,
      CompKind::Metavariable {
        ..
      }
      | CompKind::Shell {
        ..
      } => true,
    }
  }
}

/// Completion to show
#[derive(Debug)]
pub(super) struct ShowComp<'a> {
  /// value to be actually inserted by the autocomplete system
  pub(super) subst: String,

  /// pretty rendering which might include metavars, etc
  pub(super) pretty: String,

  /// Group and description
  pub(super) extra: &'a CompExtra,
}

impl fmt::Display for ShowComp<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let pretty = &self.pretty;
    match self.extra.help {
      Some(ref help) if self.subst.is_empty() => write!(f, "{pretty}: {help}"),
      Some(ref help) => write!(f, "{pretty:24} -- {help}"),
      None => f.write_str(pretty),
    }
  }
}

/// What user typed so far
#[derive(Debug)]
struct Typed<'a> {
  /// Text to complete
  text:     &'a str,
  /// Goes after `--`
  pos_only: bool,
  /// Is it a flag as opposed to a value?
  is_named: bool,
  /// Name of an argument in the same word: `-f=` or `--file=`, empty for a separate word
  prefix:   String,
}

/// Original text of an argument, `None` for flags that aren't first in a word and for anything
/// that isn't valid utf8
#[allow(
  clippy::single_call_fn,
  reason = "arguments that were split from a longer word have no text of their own, which is easy to miss in an iterator chain"
)]
fn original_text(arg: &Arg) -> Option<(&Arg, &str)> {
  let text = arg.os_str().to_str()?;
  (!(text.is_empty() && matches!(*arg, Arg::Short(..)))).then_some((arg, text))
}

/// Generate completion from collected heads
///
/// before calling this method we run parser in "complete" mode and collect live heads inside
/// `self.comp`, this part goes over collected heads and generates possible completions from
/// that
#[allow(
  clippy::single_call_fn,
  reason = "a parser runs to the end before anything is completed, so this is a separate step over what it collected"
)]
pub(super) fn check_complete(args: &State) -> Option<ParseFailure> {
  let comp = args.comp_ref()?;
  let mut texts = args.items.iter().rev().filter_map(original_text);

  // try get a current item to complete - must be non-virtual right most one
  // value must be present here, and can fail only for non-utf8 values
  // can't do much completing with non-utf8 values since bpaf needs to print them to stdout
  let (current, text) = texts.next()?;

  // For cases like "-k=val", "-kval", "--key=val", "--key val"
  // last value is going  to be either Arg::Word or Arg::Value
  // so to perform full completion we look at the preceeding item
  // and use it's value if it was a composite short/long argument
  let (pos_only, prefix, full) = match texts.next() {
    Some((name @ &(Arg::Short(_, true, _) | Arg::Long(_, true, _)), full)) => (false, format!("{name}="), full),
    Some((&Arg::PosWord(_), _)) => (true, String::new(), text),
    _ => (false, String::new(), text),
  };
  let (items, shell) = comp.complete(&Typed {
    text,
    pos_only,
    is_named: matches!(*current, Arg::Short(..) | Arg::Long(..)),
    prefix,
  });

  Some(ParseFailure::Completion(match comp.output_rev {
    0 => render_test(&items, &shell, full),

    7 => render_zsh(&items, &shell, full),
    8 => render_bash(&items, &shell, full),
    10 => render_fish(&items, &shell, full),
    11 => render_elvish(&items, &shell, full, text),
    unknown if cfg!(debug_assertions) => {
      let message = format!("Unsupported output revision {unknown}, you need to genenerate your shell completion files for the app");
      return Some(ParseFailure::Stderr(Doc::from(message.as_str())));
    }
    _ => String::new(),
  }))
}

/// check if argument can possibly match the argument passed in and returns a preferrable
/// replacement
fn arg_matches(typed: &str, name: &ShortLong) -> Option<String> {
  // "" and "-" match any flag, otherwise it's a complete short name or a start of a long one
  let matches_short = |short| typed.strip_prefix('-').and_then(|letter| letter.strip_prefix(short)) == Some("");
  let matches_long = |long: &str| typed.strip_prefix("--").is_some_and(|start| long.starts_with(start));
  let can_match =
    typed.is_empty() || typed == "-" || name.as_short().is_some_and(matches_short) || name.as_long().is_some_and(matches_long);
  can_match.then(|| name.to_string())
}

/// partial long name and exact short name match anything
#[allow(
  clippy::single_call_fn,
  reason = "commands are matched without dashes, the rule mirrors the one for flags right above it"
)]
fn cmd_matches(typed: &str, name: &str, short: Option<char>) -> bool {
  name.starts_with(typed) || short.is_some_and(|alias| typed.strip_prefix(alias) == Some(""))
}

impl Complete {
  /// Start collecting completions
  #[allow(
    clippy::single_call_fn,
    reason = "the collection starts empty and the output format never changes afterwards, so both fields stay private"
  )]
  pub(super) const fn new(output_rev: usize) -> Self {
    Self {
      comps: Vec::new(),
      output_rev,
      no_pos_ahead: false,
    }
  }

  /// Add a completion
  fn push(&mut self, kind: CompKind, extra: CompExtra) {
    self.comps.push(Comp {
      kind,
      extra,
    });
  }

  /// Add existing completion, let the shell complete it if it's a placeholder for a value
  pub(super) fn push_replaced(&mut self, comp: Comp, script: &ShellComp, depth: usize) {
    let Some(is_argument) = comp.is_metavar() else {
      self.comps.push(comp);
      return;
    };
    let kind = CompKind::Shell {
      script: *script,
      is_argument,
    };
    self.push(kind, CompExtra::described(depth, None));
  }

  /// Add a value generated by user code
  pub(super) fn push_value(&mut self, body: String, help: Option<String>, group: Option<String>, depth: usize, is_argument: bool) {
    let kind = CompKind::Value {
      body,
      is_argument,
    };
    self.push(kind, CompExtra {
      depth,
      group,
      help,
    });
  }

  /// Add existing completion
  pub(super) fn push_comp(&mut self, comp: Comp) {
    self.comps.push(comp);
  }

  /// Add existing completions
  pub(super) fn extend_comps(&mut self, comps: Vec<Comp>) {
    self.comps.extend(comps);
  }

  /// Add existing completions, put the ones without a group into this one
  pub(super) fn extend_with_group(&mut self, group: Option<&str>, comps: Vec<Comp>) {
    for mut comp in comps {
      comp.extra.group = comp.extra.group.or_else(|| group.map(str::to_owned));
      self.comps.push(comp);
    }
  }

  /// Remove all the completions
  pub(super) fn take_comps(&mut self) -> Vec<Comp> {
    mem::take(&mut self.comps)
  }

  /// Select completions for what user typed so far
  fn complete(&self, typed: &Typed<'_>) -> (Vec<ShowComp<'_>>, Vec<ShellComp>) {
    let mut items = Vec::new();
    let mut shell = Vec::new();
    // to avoid leaking items with higher depth into items with lower depth
    let max_depth = self.comps.iter().map(|comp| comp.extra.depth).max().unwrap_or(0);
    let mut only_values = false;

    let relevant = |comp: &&Comp| comp.extra.depth == max_depth && (!typed.pos_only || comp.is_pos());
    for comp in self.comps.iter().filter(relevant) {
      if comp.only_value() && !only_values {
        only_values = true;
        items.clear();
      }
      if only_values != comp.only_value() {
        continue;
      }
      if let CompKind::Shell {
        script, ..
      } = comp.kind
        && !typed.is_named
      {
        shell.push(script);
      }
      items.extend(show(comp, typed));
    }
    (items, shell)
  }
}

/// Make something to show from a completion if it matches what user typed
#[allow(
  clippy::single_call_fn,
  reason = "whether a candidate fits the typed text is independent from which candidates are considered at all"
)]
fn show<'a>(comp: &'a Comp, typed: &Typed<'_>) -> Option<ShowComp<'a>> {
  let (subst, pretty) = match comp.kind {
    CompKind::Command {
      name,
      short,
    } => cmd_matches(typed.text, name, short).then(|| (name.to_owned(), name.to_owned()))?,
    CompKind::Flag(name) => {
      let long = arg_matches(typed.text, &name)?;
      (long.clone(), long)
    }
    CompKind::Argument(name, metavar) => {
      let long = arg_matches(typed.text, &name)?;
      let pretty = format!("{long}={metavar}");
      (long, pretty)
    }
    CompKind::Value {
      ref body, ..
    } => (format!("{}{body}", typed.prefix), body.clone()),
    CompKind::Metavariable {
      meta,
      is_argument,
    } => {
      let is_flag = !is_argument && !typed.pos_only && typed.text.starts_with('-');
      (!is_flag).then(|| (String::new(), meta.to_owned()))?
    }
    CompKind::Shell {
      ..
    } => return None,
  };
  Some(ShowComp {
    subst,
    pretty,
    extra: &comp.extra,
  })
}

/// Completion hints a parser can add, nothing happens unless shell asks for completions
pub(super) trait Hints {
  /// Add a new completion hint for flag
  fn push_flag(&mut self, named: &Named);

  /// Add a new completion hint for an argument
  fn push_argument(&mut self, named: &Named, metavar: &'static str);

  /// Add a new completion hint for metadata
  ///
  /// `is_argument` is set to true when we are trying to parse the value and false if
  /// when meta
  fn push_metavar(&mut self, meta: &'static str, help: Option<&Doc>, is_argument: bool);

  /// Add a new completion hint for command
  fn push_command(&mut self, name: &'static str, short: Option<char>, help: Option<&Doc>);

  /// Insert a literal value with some description for completion
  ///
  /// In practice it's "--"
  fn push_pos_sep(&mut self);
}

impl Hints for State {
  fn push_flag(&mut self, named: &Named) {
    let depth = self.depth();
    if let Some(comp) = self.comp_mut()
      && let Some(name) = ShortLong::of(named)
    {
      comp.push(CompKind::Flag(name), CompExtra::described(depth, named.help.as_ref()));
    }
  }

  fn push_argument(&mut self, named: &Named, metavar: &'static str) {
    let depth = self.depth();
    if let Some(comp) = self.comp_mut()
      && let Some(name) = ShortLong::of(named)
    {
      let extra = CompExtra::described(depth, named.help.as_ref());
      comp.push(CompKind::Argument(name, metavar), extra);
    }
  }

  fn push_metavar(&mut self, meta: &'static str, help: Option<&Doc>, is_argument: bool) {
    let depth = self.depth();
    if let Some(comp) = self.comp_mut() {
      let kind = CompKind::Metavariable {
        meta,
        is_argument,
      };
      comp.push(kind, CompExtra::described(depth, help));
    }
  }

  fn push_command(&mut self, name: &'static str, short: Option<char>, help: Option<&Doc>) {
    let depth = self.depth();
    if let Some(comp) = self.comp_mut() {
      let kind = CompKind::Command {
        name,
        short,
      };
      comp.push(kind, CompExtra::described(depth, help));
    }
  }

  fn push_pos_sep(&mut self) {
    let depth = self.depth();
    if let Some(comp) = self.comp_mut() {
      let help = "Positional only items after this token".to_owned();
      comp.push_value("--".to_owned(), Some(help), None, depth, false);
    }
  }
}
