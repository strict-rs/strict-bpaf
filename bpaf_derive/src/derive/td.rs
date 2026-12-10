use std::mem;

use proc_macro2::Ident;
use syn::Error;
use syn::LitStr;
use syn::Path;
use syn::Result;
use syn::Visibility;
use syn::parse::Parse;
use syn::parse::ParseStream;

use super::attrs::Name;
use super::attrs::each_keyword;
use super::attrs::read_post_decor;
use super::help::Help;
use super::ir;
use super::utils::parse_arg;
use super::utils::parse_opt_arg;

/// Diagnostic for configuration that only `options` and `command` have.
const TOP_NEED_OPTIONS: &str = "You need to add `options` annotation at the beginning to use this one";

/// Diagnostic for configuration that only `command` has.
const TOP_NEED_COMMAND: &str = "You need to add `command` annotation at the beginning to use this one";

/// Diagnostic for configuration of a plain parser.
const TOP_NEED_PARSER: &str = "This annotation can't be used with either `options` or `command`";

/// Diagnostic for configuration of a command on a variant that is not one.
const VARIANT_NEEDS_COMMAND: &str = "In this context this attribute requires \"command\" annotation";

/// What to generate. `options` and `command` must come first and select the mode.
#[derive(Debug)]
pub(super) enum Mode {
  /// `command` or `command("name")`
  Command {
    /// Explicit name.
    name:    Option<LitStr>,
    /// Aliases and short help.
    details: ir::CommandDetails,
    /// Configuration of the command's own options.
    options: ir::OptionsCfg,
  },
  /// `options` or `options("cargo-name")`
  Options {
    /// Cargo subcommand name to accept in front of the options.
    cargo_helper: Option<LitStr>,
    /// Configuration of the options.
    options:      ir::OptionsCfg,
  },
  /// Neither of those.
  Parser {
    /// Help for the whole group of fields.
    group_help: Option<Help>,
  },
}

impl Mode {
  /// Configuration of the options. Plain parsers have none and are rejected with `message`.
  fn options_mut(&mut self, kw: &Ident, message: &str) -> Result<&mut ir::OptionsCfg> {
    match *self {
      Self::Command {
        ref mut options, ..
      }
      | Self::Options {
        ref mut options, ..
      } => Ok(options),
      Self::Parser {
        ..
      } => Err(Error::new_spanned(kw, message)),
    }
  }

  /// Aliases and help of a command.
  fn command_mut(&mut self, kw: &Ident) -> Result<&mut ir::CommandDetails> {
    match *self {
      Self::Command {
        ref mut details, ..
      } => Ok(details),
      Self::Options {
        ..
      }
      | Self::Parser {
        ..
      } => Err(Error::new_spanned(kw, TOP_NEED_COMMAND)),
    }
  }

  /// Parse the annotation that starts with `kw` if it configures the mode.
  fn configure(&mut self, input: ParseStream<'_>, kw: &Ident) -> Result<bool> {
    match kw.to_string().as_str() {
      "fallback_to_usage" => {
        let message = "This annotation only makes sense in combination with `options` or `command`";
        self.options_mut(kw, message)?.fallback_usage = true;
      }
      "version" => {
        let version = parse_opt_arg(input)?.map_or(ir::Version::Package, ir::Version::Given);
        self.options_mut(kw, TOP_NEED_OPTIONS)?.version = Some(version);
      }
      name @ ("header" | "footer" | "descr") => {
        let text = Some(parse_arg(input)?);
        let options = self.options_mut(kw, TOP_NEED_OPTIONS)?;
        match name {
          "header" => options.header = text,
          "footer" => options.footer = text,
          _ => options.descr = text,
        }
      }
      "usage" => self.options_mut(kw, TOP_NEED_OPTIONS)?.usage = Some(parse_arg(input)?),
      "max_width" => self.options_mut(kw, TOP_NEED_OPTIONS)?.max_width = Some(parse_arg(input)?),
      "short" => self.command_mut(kw)?.short.push(parse_arg(input)?),
      "long" => self.command_mut(kw)?.long.push(parse_arg(input)?),
      "help" => self.command_mut(kw)?.help = Some(parse_arg(input)?),
      "group_help" => {
        let Self::Parser {
          ref mut group_help,
        } = *self
        else {
          return Err(Error::new_spanned(kw, TOP_NEED_PARSER));
        };
        *group_help = Some(parse_arg(input)?);
      }
      _ => return Ok(false),
    }
    Ok(true)
  }
}

impl Default for Mode {
  fn default() -> Self {
    Self::Parser {
      group_help: None
    }
  }
}

/// Annotations of the whole type.
#[derive(Debug, Default)]
pub(super) struct TopInfo {
  /// Visibility of the generated function when it differs from the type.
  pub(super) visibility:     Option<Visibility>,
  /// Name of the generated function.
  pub(super) custom_name:    Option<Ident>,
  /// Add `.boxed()` at the end.
  pub(super) boxed:          bool,
  /// Don't convert the doc comment to help.
  pub(super) ignore_rustdoc: bool,
  /// Keep the arguments of the whole parser together.
  pub(super) adjacency:      Option<ir::Adjacency>,
  /// What to generate.
  pub(super) mode:           Mode,
  /// Decorators applied to the whole parser.
  pub(super) attrs:          Vec<ir::PostDecor>,
  /// Custom path to the `bpaf` crate.
  pub(super) bpaf_path:      Option<Path>,
}

impl TopInfo {
  /// Parse the annotation that starts with `kw`.
  fn accept(&mut self, input: ParseStream<'_>, kw: &Ident, first: bool) -> Result<()> {
    if self.mode.configure(input, kw)? {
      return Ok(());
    }
    match kw.to_string().as_str() {
      "options" if first => {
        self.mode = Mode::Options {
          cargo_helper: parse_opt_arg(input)?,
          options:      ir::OptionsCfg::default(),
        };
      }
      "command" if first => {
        self.mode = Mode::Command {
          name:    parse_opt_arg(input)?,
          details: ir::CommandDetails::default(),
          options: ir::OptionsCfg::default(),
        };
      }
      "options" => {
        let message = "This annotation must be first and used only once: try `#[bpaf(options, ...`";
        return Err(Error::new_spanned(kw, message));
      }
      "command" => {
        let message = "This annotation must be first: try `#[bpaf(command, ...`";
        return Err(Error::new_spanned(kw, message));
      }
      "private" => self.visibility = Some(Visibility::Inherited),
      "generate" => self.custom_name = parse_arg(input)?,
      "boxed" => self.boxed = true,
      "adjacent" => self.adjacency = self.adjacency.or(Some(ir::Adjacency::Adjacent)),
      "start_adjacent" => self.adjacency = Some(ir::Adjacency::StartAdjacent),
      "ignore_rustdoc" => self.ignore_rustdoc = true,
      "path" => self.bpaf_path = Some(parse_arg(input)?),
      _ => {
        let unexpected = || Error::new_spanned(kw, "Unexpected attribute for top level annotation");
        self.attrs.push(read_post_decor(input, kw)?.ok_or_else(unexpected)?);
      }
    }
    Ok(())
  }
}

impl Parse for TopInfo {
  fn parse(input: ParseStream<'_>) -> Result<Self> {
    let mut top = Self::default();
    let mut first = true;
    each_keyword(input, |kw| top.accept(input, kw, mem::take(&mut first)))?;
    Ok(top)
  }
}

/// Annotations of an enum variant.
#[derive(Debug, Default)]
pub(super) struct VariantAttrs {
  /// Leave the variant out of the parser.
  pub(super) skip:  bool,
  /// Everything else, in order.
  pub(super) attrs: Vec<VariantAttr>,
}

/// A single annotation of an enum variant.
#[derive(Debug)]
pub(super) enum VariantAttr {
  /// `command` or `command("name")`
  Command(Option<LitStr>),
  /// `fallback_to_usage`
  FallbackUsage,
  /// Name of the flag that selects a unit variant.
  Name(Name),
  /// Configuration of the options behind the command.
  Option(ir::VariantOption),
  /// A call that follows the parser.
  Call(ir::VariantCall),
}

impl VariantAttrs {
  /// Parse the annotation that starts with `kw`.
  fn accept(&mut self, input: ParseStream<'_>, kw: &Ident, starts_with_command: bool) -> Result<()> {
    let attr = match kw.to_string().as_str() {
      "skip" => {
        self.skip = true;
        return Ok(());
      }
      "command" => VariantAttr::Command(parse_opt_arg(input)?),
      "short" if starts_with_command => VariantAttr::Call(ir::VariantCall::CommandShort(parse_arg(input)?)),
      "long" if starts_with_command => VariantAttr::Call(ir::VariantCall::CommandLong(parse_arg(input)?)),
      "fallback_to_usage" if starts_with_command => VariantAttr::FallbackUsage,
      "hide" => VariantAttr::Call(ir::VariantCall::Hide),
      "adjacent" => VariantAttr::Call(ir::VariantCall::Adjacent),
      "usage" if self.attrs.iter().any(|attr| matches!(*attr, VariantAttr::Command(_))) => {
        VariantAttr::Option(ir::VariantOption::Usage(parse_arg(input)?))
      }
      "fallback_to_usage" | "usage" => return Err(Error::new_spanned(kw, VARIANT_NEEDS_COMMAND)),
      "header" => VariantAttr::Option(ir::VariantOption::Header(parse_arg(input)?)),
      "footer" => VariantAttr::Option(ir::VariantOption::Footer(parse_arg(input)?)),
      _ => {
        let unexpected = || Error::new_spanned(kw, "Unexpected attribute for enum variant annotation");
        VariantAttr::Name(Name::read(input, kw)?.ok_or_else(unexpected)?)
      }
    };
    self.attrs.push(attr);
    Ok(())
  }
}

impl Parse for VariantAttrs {
  fn parse(input: ParseStream<'_>) -> Result<Self> {
    let starts_with_command = input.fork().parse::<Ident>()? == "command";
    let mut variant = Self::default();
    each_keyword(input, |kw| variant.accept(input, kw, starts_with_command))?;
    Ok(variant)
  }
}
