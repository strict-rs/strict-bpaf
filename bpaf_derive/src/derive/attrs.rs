use proc_macro2::Ident;
use proc_macro2::Span;
use syn::Attribute;
use syn::Error;
use syn::Expr;
use syn::LitChar;
use syn::LitStr;
use syn::Result;
use syn::Type;
use syn::parse::Parse;
use syn::parse::ParseStream;
use syn::token;

use super::help::Help;
use super::ir;
use super::utils::doc_comment;
use super::utils::parse_arg;
use super::utils::parse_arg2;
use super::utils::parse_opt_arg;
use super::utils::to_kebab_case;

/// Walk the comma separated content of `#[bpaf(...)]` and hand every keyword to `accept`, which
/// consumes the keyword's arguments.
pub(super) fn each_keyword(input: ParseStream<'_>, mut accept: impl FnMut(&Ident) -> Result<()>) -> Result<()> {
  loop {
    accept(&input.parse()?)?;
    if input.is_empty() {
      return Ok(());
    }
    let _comma: token::Comma = input.parse()?;
    if input.is_empty() {
      return Ok(());
    }
  }
}

/// A name annotation, possibly leaving the name itself to the annotated field or variant.
#[derive(Debug)]
pub(super) enum Name {
  /// `short` or `short('n')`
  Short {
    /// Explicit name.
    name: Option<LitChar>,
    /// Keyword position.
    span: Span,
  },
  /// `long` or `long("name")`
  Long {
    /// Explicit name.
    name: Option<LitStr>,
    /// Keyword position.
    span: Span,
  },
  /// `env("NAME")`, always explicit.
  Env(Box<Expr>),
}

impl Name {
  /// Parse a name annotation if `kw` starts one.
  pub(super) fn read(input: ParseStream<'_>, kw: &Ident) -> Result<Option<Self>> {
    let span = kw.span();
    match kw.to_string().as_str() {
      "short" => Ok(Self::Short {
        name: parse_opt_arg(input)?,
        span,
      }),
      "long" => Ok(Self::Long {
        name: parse_opt_arg(input)?,
        span,
      }),
      "env" => parse_arg(input).map(Self::Env),
      _ => return Ok(None),
    }
    .map(Some)
  }

  /// Fill in a missing name from the annotated field or variant.
  pub(super) fn resolve(self, owner: Option<&Ident>) -> Result<ir::StrictName> {
    match self {
      Self::Short {
        name: Some(name), ..
      } => Ok(ir::StrictName::Short(name)),
      Self::Short {
        name: None,
        span,
      } => {
        let ident = owner.ok_or_else(|| {
          Error::new(
            span,
            "Can't derive an explicit name for unnamed struct, try adding a name here like short('f')",
          )
        })?;
        let first = to_kebab_case(&ident.to_string()).chars().next();
        let letter = first.ok_or_else(|| Error::new(span, "Can't derive a short name from an empty identifier"))?;
        Ok(ir::StrictName::Short(LitChar::new(letter, span)))
      }
      Self::Long {
        name: Some(name), ..
      } => Ok(ir::StrictName::Long(name)),
      Self::Long {
        name: None,
        span,
      } => {
        let ident = owner.ok_or_else(|| {
          Error::new(
            span,
            "Can't derive an explicit name for unnamed struct, try adding a name here like long(\"arg\")",
          )
        })?;
        Ok(ir::StrictName::Long(long_name(ident, span)))
      }
      Self::Env(variable) => Ok(ir::StrictName::Env(variable)),
    }
  }
}

/// Long name derived from an identifier.
pub(super) fn long_name(ident: &Ident, span: Span) -> LitStr {
  LitStr::new(&to_kebab_case(&ident.to_string()), span)
}

/// A consumer annotation and where it was written.
#[derive(Debug)]
pub(super) struct Consumer {
  /// Keyword position, or the field type for a derived consumer.
  pub(super) span:   Span,
  /// What was written.
  pub(super) syntax: ConsumerSyntax,
}

/// How much of a consumer its annotation spells out.
#[derive(Debug)]
pub(super) enum ConsumerSyntax {
  /// Everything except for a type that can come from the field.
  Written(Box<ir::Consumer>),
  /// `external` without a path: the field name selects the function to call.
  FieldExternal,
}

/// Parse a consumer annotation if `kw` starts one.
#[allow(
  clippy::single_call_fn,
  reason = "consumers are the one keyword group allowed at most once per field, so the caller checks the parsed group as a whole"
)]
fn read_consumer(input: ParseStream<'_>, kw: &Ident) -> Result<Option<ConsumerSyntax>> {
  let consumer = match kw.to_string().as_str() {
    "argument" => ir::Consumer::Argument {
      ty:      turbofish(input)?,
      metavar: read_metavar(input)?,
    },
    "positional" => ir::Consumer::Positional {
      ty:      turbofish(input)?,
      metavar: read_metavar(input)?,
    },
    "any" => {
      let ty = turbofish(input)?;
      let (metavar, check) = parse_arg2(input)?;
      ir::Consumer::Any {
        ty,
        metavar,
        check,
      }
    }
    "switch" => ir::Consumer::Switch,
    "flag" => {
      let (present, absent) = parse_arg2(input)?;
      ir::Consumer::Flag {
        present,
        absent,
      }
    }
    "req_flag" => ir::Consumer::ReqFlag {
      present: parse_arg(input)?,
    },
    "external" => match parse_opt_arg(input)? {
      Some(path) => ir::Consumer::External(path),
      None => return Ok(Some(ConsumerSyntax::FieldExternal)),
    },
    "pure" => ir::Consumer::Pure(parse_arg(input)?),
    "pure_with" => ir::Consumer::PureWith(parse_arg(input)?),
    _ => return Ok(None),
  };
  Ok(Some(ConsumerSyntax::Written(Box::new(consumer))))
}

/// Parse an optional `::<T>`.
fn turbofish(input: ParseStream<'_>) -> Result<Option<Type>> {
  if !input.peek(token::PathSep) {
    return Ok(None);
  }
  let _separator: token::PathSep = input.parse()?;
  let _open: token::Lt = input.parse()?;
  let ty = input.parse()?;
  let _close: token::Gt = input.parse()?;
  Ok(Some(ty))
}

/// Parse an optional `("METAVAR")`.
fn read_metavar(input: ParseStream<'_>) -> Result<ir::Metavar> {
  Ok(parse_opt_arg(input)?.map_or(ir::Metavar::Default, ir::Metavar::Given))
}

/// A call to apply after the consumer and where it was written.
#[derive(Debug)]
pub(super) struct Post {
  /// Keyword position.
  pub(super) span: Span,
  /// The call itself.
  pub(super) call: ir::Post,
}

/// Parse a call that can change the type of the result if `kw` starts one.
#[allow(
  clippy::single_call_fn,
  reason = "type-changing calls are valid on fields only, while the decorators parsed next to them are shared with whole types"
)]
fn read_post_parse(input: ParseStream<'_>, kw: &Ident) -> Result<Option<ir::PostParse>> {
  Ok(Some(match kw.to_string().as_str() {
    "adjacent" => ir::PostParse::Adjacent,
    "start_adjacent" => ir::PostParse::StartAdjacent,
    "catch" => ir::PostParse::Catch,
    "many" => ir::PostParse::Many,
    "collect" => ir::PostParse::Collect,
    "count" => ir::PostParse::Count,
    "map" => ir::PostParse::Map(parse_arg(input)?),
    "optional" => ir::PostParse::Optional,
    "parse" => ir::PostParse::Parse(parse_arg(input)?),
    "strict" => ir::PostParse::Strict,
    "non_strict" => ir::PostParse::NonStrict,
    "some" => ir::PostParse::Some(parse_arg(input)?),
    "anywhere" => ir::PostParse::Anywhere,
    _ => return Ok(None),
  }))
}

/// Parse a call that keeps the type of the result if `kw` starts one.
pub(super) fn read_post_decor(input: ParseStream<'_>, kw: &Ident) -> Result<Option<ir::PostDecor>> {
  Ok(Some(match kw.to_string().as_str() {
    "complete" => ir::PostDecor::Complete(parse_arg(input)?),
    "group" => ir::PostDecor::CompleteGroup(parse_arg(input)?),
    "complete_shell" => ir::PostDecor::CompleteShell(parse_arg(input)?),
    "debug_fallback" => ir::PostDecor::DebugFallback,
    "display_fallback" => ir::PostDecor::DisplayFallback,
    "format_fallback" => ir::PostDecor::FormatFallback(parse_arg(input)?),
    "fallback" => ir::PostDecor::Fallback(parse_arg(input)?),
    "last" => ir::PostDecor::Last,
    "fallback_with" => ir::PostDecor::FallbackWith(parse_arg(input)?),
    "group_help" => ir::PostDecor::GroupHelp(parse_arg(input)?),
    "guard" => {
      let (check, message) = parse_arg2(input)?;
      ir::PostDecor::Guard(check, message)
    }
    "hide" => ir::PostDecor::Hide,
    "hide_usage" => ir::PostDecor::HideUsage,
    "custom_usage" => ir::PostDecor::CustomUsage(parse_arg(input)?),
    _ => return Ok(None),
  }))
}

/// Annotations of a single field.
#[derive(Debug, Default)]
pub(super) struct FieldAttrs {
  /// Names given with `short`, `long` and `env`.
  pub(super) naming:         Vec<Name>,
  /// Explicit consumer.
  pub(super) consumer:       Option<Consumer>,
  /// Calls to apply after the consumer.
  pub(super) postpr:         Vec<Post>,
  /// Help given with `help(expr)`.
  pub(super) help:           Option<Help>,
  /// Don't use the doc comment as help.
  pub(super) ignore_rustdoc: bool,
}

impl FieldAttrs {
  /// Parse the annotation that starts with `kw`.
  fn accept(&mut self, input: ParseStream<'_>, kw: &Ident) -> Result<()> {
    let span = kw.span();
    if kw == "ignore_rustdoc" {
      self.ignore_rustdoc = true;
    } else if kw == "help" {
      if self.help.replace(parse_arg(input)?).is_some() {
        return Err(Error::new(span, "Structure annotation can have only one help attribute"));
      }
    } else if let Some(name) = Name::read(input, kw)? {
      self.naming.push(name);
    } else if let Some(syntax) = read_consumer(input, kw)? {
      let consumer = Consumer {
        span,
        syntax,
      };
      if self.consumer.replace(consumer).is_some() {
        return Err(Error::new(span, "Structure annotation can have only one consumer attribute"));
      }
    } else if let Some(call) = read_post_parse(input, kw)? {
      self.postpr.push(Post {
        span,
        call: ir::Post::Parse(call),
      });
    } else if let Some(call) = read_post_decor(input, kw)? {
      self.postpr.push(Post {
        span,
        call: ir::Post::Decor(call),
      });
    } else {
      return Err(Error::new(span, "Unexpected attribute in field annotation"));
    }
    Ok(())
  }
}

impl Parse for FieldAttrs {
  fn parse(input: ParseStream<'_>) -> Result<Self> {
    let mut attrs = Self::default();
    each_keyword(input, |kw| attrs.accept(input, kw))?;
    Ok(attrs)
  }
}

/// Parse the `#[bpaf(...)]` annotation and collect the doc comment of an item.
pub(super) fn parse_bpaf_doc_attrs<T>(attrs: &[Attribute]) -> Result<(T, Option<String>)>
where
  T: Parse + Default,
{
  let mut lines = Vec::new();
  let mut parsed = T::default();
  for attr in attrs {
    if attr.path().is_ident("doc") {
      lines.extend(doc_comment(attr));
    } else if attr.path().is_ident("bpaf") {
      parsed = attr.parse_args()?;
    } else {
      // attributes of other macros and of the compiler
    }
  }
  Ok((parsed, (!lines.is_empty()).then(|| lines.join("\n"))))
}
