//! Validated intermediate representation: the boundary between parsing and code generation.
//!
//! Everything here is fully *resolved*: names are filled in, implicit `optional`/`many` are
//! materialised, a command always has a name, an `external` always has a path, and there are no
//! spans or `Result`s. Code generation over these types therefore cannot fail: validation,
//! defaulting and inference all happen once, in `lower`.

use std::collections::VecDeque;

use proc_macro2::Ident;
use syn::Expr;
use syn::LitChar;
use syn::LitStr;
use syn::Path;
use syn::Type;
use syn::Visibility;

use super::help::Help;

/// A fully resolved top-level parser definition.
#[derive(Debug)]
pub(super) struct Top {
  /// Type the parser produces.
  pub(super) ty:        Ident,
  /// Visibility of the generated function.
  pub(super) vis:       Visibility,
  /// Name of the generated function.
  pub(super) generate:  Ident,
  /// Parsers for the fields or variants.
  pub(super) body:      Body,
  /// What the generated function returns.
  pub(super) mode:      Mode,
  /// Emit `.boxed()` last.
  pub(super) boxed:     bool,
  /// Keep the arguments of the whole parser together.
  pub(super) adjacency: Option<Adjacency>,
  /// Decorators applied to the whole parser.
  pub(super) attrs:     Vec<PostDecor>,
  /// Path that replaces `::bpaf` in the generated function.
  pub(super) bpaf_path: Option<Path>,
}

/// How a parser keeps its arguments together on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Adjacency {
  /// `.adjacent()`
  Adjacent,
  /// `.start_adjacent()`: anchored at the leftmost argument.
  StartAdjacent,
}

/// A single struct branch, or the alternatives of an enum.
#[derive(Debug)]
pub(super) enum Body {
  /// The fields of a struct.
  Single(Branch),
  /// The variants of an enum that were not skipped.
  Alternatives(Vec<EnumBranch>),
}

/// An enum variant and the calls that follow its parser.
#[derive(Debug)]
pub(super) struct EnumBranch {
  /// Parser for the variant's fields.
  pub(super) branch: Branch,
  /// Calls applied to that parser, in order.
  pub(super) calls:  Vec<VariantCall>,
}

/// A constructor and the parsers for its fields.
#[derive(Debug)]
pub(super) struct Branch {
  /// `Some(Enum)` for enum variants (emitted as `Enum::`), `None` for a plain struct.
  pub(super) enum_name: Option<Ident>,
  /// Struct or variant name.
  pub(super) ident:     Ident,
  /// Parsers for its fields.
  pub(super) fields:    Fields,
}

/// The fields of a constructor.
#[derive(Debug)]
pub(super) enum Fields {
  /// `Con { a, b }`
  Named(Vec<Field>),
  /// `Con(a, b)`
  Unnamed(Vec<Field>),
  /// A unit constructor selected by a flag.
  Unit {
    /// Names of that flag; lowering adds a long name when none is given.
    names: Vec<StrictName>,
    /// Help for that flag.
    help:  Option<Help>,
  },
  /// The unit constructor of a command: selecting the command is enough to produce it.
  Pure,
}

/// A field and the parser that produces it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Field {
  /// Field name, absent in tuple constructors.
  pub(super) name:     Option<Ident>,
  /// Names of the consumer: short and long ones first, environment variables last.
  pub(super) names:    Vec<StrictName>,
  /// How the value is consumed.
  pub(super) consumer: Consumer,
  /// Calls applied to the consumer, in order.
  pub(super) postpr:   Vec<Post>,
  /// Help for the consumer.
  pub(super) help:     Option<Help>,
}

/// How a field consumes a value.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Consumer {
  /// `switch()`
  Switch,
  /// `flag(present, absent)`
  Flag {
    /// Value produced when the flag is present.
    present: Box<Expr>,
    /// Value produced when it is absent.
    absent:  Box<Expr>,
  },
  /// `req_flag(present)`
  ReqFlag {
    /// Value produced when the flag is present.
    present: Box<Expr>,
  },
  /// `any::<ty, _, _>(metavar, check)`
  Any {
    /// Type handed to `check`.
    ty:      Option<Type>,
    /// Placeholder shown in help.
    metavar: LitStr,
    /// Function that accepts or rejects the value.
    check:   Box<Expr>,
  },
  /// `argument::<ty>(metavar)`
  Argument {
    /// Type parsed from the command line.
    ty:      Option<Type>,
    /// Placeholder shown in help.
    metavar: Metavar,
  },
  /// `positional::<ty>(metavar)`
  Positional {
    /// Type parsed from the command line.
    ty:      Option<Type>,
    /// Placeholder shown in help.
    metavar: Metavar,
  },
  /// A call to another function that returns a parser.
  External(Path),
  /// `pure(expr)`
  Pure(Box<Expr>),
  /// `pure_with(expr)`
  PureWith(Box<Expr>),
}

impl Consumer {
  /// Does this consumer start from `short`, `long` or `env`?
  pub(super) const fn needs_name(&self) -> bool {
    matches!(
      *self,
      Self::Switch | Self::Flag { .. } | Self::ReqFlag { .. } | Self::Argument { .. }
    )
  }
}

/// Metavar for `argument` and `positional`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Metavar {
  /// Written in the annotation.
  Given(LitStr),
  /// Rendered as `"ARG"`.
  Default,
}

/// A resolved name.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum StrictName {
  /// `short('n')`
  Short(LitChar),
  /// `long("name")`
  Long(LitStr),
  /// `env("NAME")`
  Env(Box<Expr>),
}

/// Method call in the generated code.
pub(super) trait MethodCall {
  /// Is this a method of the `Parser` trait, as opposed to one of `Cx`?
  fn is_parser_method(&self) -> bool;
}

/// A call applied to a field's consumer.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Post {
  /// Can change the type of the result.
  Parse(PostParse),
  /// Can't change the type but can change the behavior.
  Decor(PostDecor),
}

impl MethodCall for Post {
  fn is_parser_method(&self) -> bool {
    match *self {
      Self::Parse(ref call) => call.is_parser_method(),
      Self::Decor(ref call) => call.is_parser_method(),
    }
  }
}

/// Calls that can change the type of the result.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PostParse {
  /// `adjacent()`
  Adjacent,
  /// `start_adjacent()`
  StartAdjacent,
  /// `catch()`
  Catch,
  /// `many()`
  Many,
  /// `collect()`
  Collect,
  /// `count()`
  Count,
  /// `some(message)`
  Some(Box<Expr>),
  /// `map(function)`
  Map(Box<Expr>),
  /// `optional()`
  Optional,
  /// `parse(function)`
  Parse(Box<Expr>),
  /// `strict()`
  Strict,
  /// `non_strict()`
  NonStrict,
  /// `anywhere()`
  Anywhere,
}

impl MethodCall for PostParse {
  fn is_parser_method(&self) -> bool {
    match *self {
      Self::Many | Self::Collect | Self::Count | Self::Some(_) | Self::Map(_) | Self::Optional | Self::Parse(_) => true,
      Self::Adjacent | Self::StartAdjacent | Self::Catch | Self::Strict | Self::NonStrict | Self::Anywhere => false,
    }
  }
}

/// Calls that keep the type of the result.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PostDecor {
  /// `complete(function)`
  Complete(Box<Expr>),
  /// `group(name)`
  CompleteGroup(LitStr),
  /// `complete_shell(completion)`
  CompleteShell(Box<Expr>),
  /// `debug_fallback()`
  DebugFallback,
  /// `display_fallback()`
  DisplayFallback,
  /// `format_fallback(formatter)`
  FormatFallback(Box<Expr>),
  /// `fallback(value)`
  Fallback(Box<Expr>),
  /// `fallback_with(function)`
  FallbackWith(Box<Expr>),
  /// `last()`
  Last,
  /// `group_help(doc)`
  GroupHelp(Box<Expr>),
  /// `guard(check, message)`
  Guard(Box<Expr>, Box<Expr>),
  /// `hide()`
  Hide,
  /// `custom_usage(usage)`
  CustomUsage(Box<Expr>),
  /// `hide_usage()`
  HideUsage,
}

impl MethodCall for PostDecor {
  fn is_parser_method(&self) -> bool {
    match *self {
      Self::Complete(_)
      | Self::CompleteShell(_)
      | Self::Fallback(_)
      | Self::FallbackWith(_)
      | Self::Last
      | Self::GroupHelp(_)
      | Self::Guard(..)
      | Self::Hide
      | Self::CustomUsage(_)
      | Self::HideUsage => true,
      Self::CompleteGroup(_) | Self::DebugFallback | Self::DisplayFallback | Self::FormatFallback(_) => false,
    }
  }
}

/// What the generated function returns.
#[derive(Debug)]
pub(super) enum Mode {
  /// A parser for a subcommand.
  Command {
    /// Primary name.
    name:    LitStr,
    /// Aliases and short help.
    details: CommandDetails,
    /// Configuration of the command's own options.
    options: OptionsCfg,
  },
  /// An `OptionParser`.
  Options {
    /// Cargo subcommand name to accept in front of the options.
    cargo_helper: Option<LitStr>,
    /// Configuration of the options.
    options:      OptionsCfg,
  },
  /// A plain parser.
  Parser {
    /// Help for the whole group of fields.
    group_help: Option<Help>,
  },
}

/// Everything about a command except its primary name.
#[derive(Debug, Default)]
pub(super) struct CommandDetails {
  /// Visible long aliases.
  pub(super) long:  Vec<LitStr>,
  /// Short aliases.
  pub(super) short: Vec<LitChar>,
  /// Help shown in the list of commands.
  pub(super) help:  Option<Help>,
}

/// Configuration applied after `.to_options()`.
#[derive(Debug, Default)]
pub(super) struct OptionsCfg {
  /// Print usage when there are no arguments.
  pub(super) fallback_usage: bool,
  /// Program version.
  pub(super) version:        Option<Version>,
  /// First section of the help message.
  pub(super) descr:          Option<Help>,
  /// Text before the list of options.
  pub(super) header:         Option<Help>,
  /// Text after the list of options.
  pub(super) footer:         Option<Help>,
  /// Custom usage line.
  pub(super) usage:          Option<Box<Expr>>,
  /// Width limit of the help message.
  pub(super) max_width:      Option<Box<Expr>>,
}

/// Where the program version comes from.
#[derive(Debug)]
pub(super) enum Version {
  /// `CARGO_PKG_VERSION` of the crate that uses the derive.
  Package,
  /// Written in the annotation.
  Given(Box<Expr>),
}

/// Calls applied to the parser of an enum variant.
#[derive(Debug)]
pub(super) enum VariantCall {
  /// `to_options()`, its configuration, then `command(name)`.
  Command {
    /// Primary name.
    name:    LitStr,
    /// Configuration calls in between, in order.
    options: VecDeque<VariantOption>,
  },
  /// `short('n')` of a command.
  CommandShort(LitChar),
  /// `long("name")` of a command.
  CommandLong(LitStr),
  /// `adjacent()`
  Adjacent,
  /// `hide()`
  Hide,
}

impl MethodCall for VariantCall {
  fn is_parser_method(&self) -> bool {
    match *self {
      // `to_options` comes first
      Self::Command {
        ..
      }
      | Self::Hide => true,
      Self::CommandShort(_) | Self::CommandLong(_) | Self::Adjacent => false,
    }
  }
}

impl VariantCall {
  /// Configuration calls, for a command.
  pub(super) const fn options_mut(&mut self) -> Option<&mut VecDeque<VariantOption>> {
    match *self {
      Self::Command {
        ref mut options, ..
      } => Some(options),
      Self::CommandShort(_) | Self::CommandLong(_) | Self::Adjacent | Self::Hide => None,
    }
  }
}

/// Configuration of the options behind a variant's command.
#[derive(Debug)]
pub(super) enum VariantOption {
  /// `fallback_to_usage()`
  FallbackUsage,
  /// `descr(text)`
  Descr(Help),
  /// `header(text)`
  Header(Help),
  /// `footer(text)`
  Footer(Help),
  /// `usage(text)`
  Usage(Box<Expr>),
}
