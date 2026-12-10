//! Stage B: lowering the raw tree into the validated `ir`.
//!
//! All defaulting, name inference, consumer derivation, implicit `optional`/`many` insertion,
//! command-name defaulting and validation happens here, so code generation cannot fail.

use std::collections::VecDeque;

use proc_macro2::Ident;
use syn::Error;
use syn::Expr;
use syn::ExprTuple;
use syn::Result;
use syn::Type;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned as _;
use syn::token;

use super::attrs::Consumer;
use super::attrs::ConsumerSyntax;
use super::attrs::FieldAttrs;
use super::attrs::Name;
use super::attrs::long_name;
use super::field::Shape;
use super::help::Help;
use super::ir;
use super::parse::RawBody;
use super::parse::RawField;
use super::parse::RawFields;
use super::parse::RawTop;
use super::parse::RawVariant;
use super::td::Mode;
use super::td::TopInfo;
use super::td::VariantAttr;
use super::utils::DocSections;
use super::utils::to_snake_case;

/// Lower a raw item into the validated [`ir::Top`].
#[allow(
  clippy::single_call_fn,
  reason = "lowering is where a declaration is accepted or rejected, and its tests inspect the result before code generation"
)]
pub(super) fn lower(raw: RawTop) -> Result<ir::Top> {
  let RawTop {
    ty,
    vis,
    annotations:
      TopInfo {
        visibility,
        custom_name,
        boxed,
        ignore_rustdoc,
        adjacency,
        mode,
        attrs,
        bpaf_path,
      },
    docs,
    body,
  } = raw;

  let mut lowered = match body {
    RawBody::Struct(fields) => {
      let mut resolved = lower_fields(fields)?;
      add_implicit_name(&mut resolved, &ty);
      ir::Body::Single(ir::Branch {
        enum_name: None,
        ident:     ty.clone(),
        fields:    resolved,
      })
    }
    RawBody::Enum(variants) => ir::Body::Alternatives(
      variants
        .into_iter()
        .filter(|variant| !variant.annotations.skip)
        .map(|variant| lower_variant(variant, &ty))
        .collect::<Result<_>>()?,
    ),
  };
  let resolved_mode = lower_mode(mode, docs.filter(|_| !ignore_rustdoc), &ty, &mut lowered)?;

  Ok(ir::Top {
    vis: visibility.unwrap_or(vis),
    generate: custom_name.unwrap_or_else(|| Ident::new(&to_snake_case(&ty.to_string()), ty.span())),
    ty,
    body: lowered,
    mode: resolved_mode,
    boxed,
    adjacency,
    attrs,
    bpaf_path,
  })
}

/// Name a command and spread the doc comment over the help of the selected mode.
#[allow(
  clippy::single_call_fn,
  reason = "mode resolution owns the rules for command names and type-level docs, which the body does not depend on"
)]
fn lower_mode(mode: Mode, docs: Option<String>, ty: &Ident, body: &mut ir::Body) -> Result<ir::Mode> {
  Ok(match mode {
    Mode::Command {
      name,
      details,
      mut options,
    } => {
      match *body {
        ir::Body::Single(ref mut branch) => select_by_command(&mut branch.fields),
        ir::Body::Alternatives(_) => {
          if let Some(ref given) = name {
            return Err(Error::new(given.span(), "You can't annotate `enum` with a named command."));
          }
        }
      }
      add_docs(&mut options, docs);
      ir::Mode::Command {
        name: name.unwrap_or_else(|| long_name(ty, ty.span())),
        details,
        options,
      }
    }
    Mode::Options {
      cargo_helper,
      mut options,
    } => {
      add_docs(&mut options, docs);
      ir::Mode::Options {
        cargo_helper,
        options,
      }
    }
    Mode::Parser {
      group_help,
    } => ir::Mode::Parser {
      group_help: group_help.or_else(|| docs.map(Help::from)),
    },
  })
}

/// Use the sections of a doc comment for the help that annotations leave unset.
fn add_docs(options: &mut ir::OptionsCfg, docs: Option<String>) {
  let Some(text) = docs else {
    return;
  };
  let sections = DocSections::split(&text);
  options.descr = options.descr.take().or_else(|| sections.descr.map(Help::from));
  options.header = options.header.take().or_else(|| sections.header.map(Help::from));
  options.footer = options.footer.take().or_else(|| sections.footer.map(Help::from));
}

/// Lower every field of a constructor.
fn lower_fields(fields: RawFields) -> Result<ir::Fields> {
  Ok(match fields {
    RawFields::Named(named) => ir::Fields::Named(named.into_iter().map(lower_field).collect::<Result<_>>()?),
    RawFields::Unnamed(unnamed) => ir::Fields::Unnamed(unnamed.into_iter().map(lower_field).collect::<Result<_>>()?),
    RawFields::Unit => ir::Fields::Unit {
      names: Vec::new(),
      help:  None,
    },
  })
}

/// A command already selects its unit constructor, so no flag is needed.
fn select_by_command(fields: &mut ir::Fields) {
  if matches!(*fields, ir::Fields::Unit { .. }) {
    *fields = ir::Fields::Pure;
  }
}

/// The flag behind a unit constructor gets a long name unless it has a short or a long one.
fn add_implicit_name(fields: &mut ir::Fields, ident: &Ident) {
  if let ir::Fields::Unit {
    ref mut names, ..
  } = *fields
    && names.iter().all(|name| matches!(*name, ir::StrictName::Env(_)))
  {
    names.push(ir::StrictName::Long(long_name(ident, ident.span())));
  }
}

/// Lower a single field.
pub(super) fn lower_field(raw: RawField) -> Result<ir::Field> {
  let RawField {
    name,
    ty,
    annotations: FieldAttrs {
      naming,
      consumer,
      postpr,
      help,
      ignore_rustdoc,
    },
    docs,
  } = raw;

  let derived = consumer.is_none();
  let Consumer {
    span,
    syntax,
  } = match consumer {
    Some(explicit) => explicit,
    None => derive_consumer(name.is_some() || !naming.is_empty(), &ty)?,
  };
  let resolved = match syntax {
    ConsumerSyntax::Written(written) => with_field_type(*written, &ty),
    ConsumerSyntax::FieldExternal => {
      let field = name
        .as_ref()
        .ok_or_else(|| Error::new(span, "Can't derive name for this external, try specifying one"))?;
      ir::Consumer::External(Ident::new(&to_snake_case(&field.to_string()), field.span()).into())
    }
  };

  let (mut names, variables) = naming
    .into_iter()
    .map(|annotation| annotation.resolve(name.as_ref()))
    .collect::<Result<Vec<_>>>()?
    .into_iter()
    .partition::<Vec<_>, _>(|resolved_name| !matches!(*resolved_name, ir::StrictName::Env(_)));
  if !resolved.needs_name() {
    if !names.is_empty() {
      return Err(Error::new_spanned(ty, "field doesn't take a name annotation"));
    }
  } else if names.is_empty() {
    let message = "This consumer needs a name, you can specify it with long(\"name\") or short('n')";
    let field = name.as_ref().ok_or_else(|| Error::new(span, message))?;
    names.push(implicit_name(field).resolve(Some(field))?);
  } else {
    // explicitly named
  }
  names.extend(variables);

  if derived && let Some(post) = postpr.iter().find(|post| matches!(post.call, ir::Post::Parse(_))) {
    return Err(Error::new(post.span, "Can't derive implicit consumer with this annotation present"));
  }
  let calls = postpr.into_iter().map(|post| post.call).collect::<Vec<_>>();
  let implicit = implicit_call(&resolved, &calls, &ty);

  Ok(ir::Field {
    name,
    names,
    consumer: resolved,
    postpr: implicit.into_iter().chain(calls).collect(),
    help: help.or_else(|| docs.filter(|_| !ignore_rustdoc).map(Help::from)),
  })
}

/// Pick a consumer for a field without one, judging by its type and whether it has a name.
#[allow(
  clippy::single_call_fn,
  reason = "consumer inference is a decision table over names and types, kept apart from resolving what the user wrote"
)]
fn derive_consumer(has_name: bool, ty: &Type) -> Result<Consumer> {
  let consumer = match (Shape::of(ty), has_name) {
    (Shape::Bool, true) => ir::Consumer::Switch,
    (Shape::Bool, false) => {
      let message = "Refusing to derive a positional item for bool, you can fix this by either adding a short/long name or making it \
                     positional explicitly";
      return Err(Error::new(ty.span(), message));
    }
    (Shape::Unit, true) => ir::Consumer::ReqFlag {
      present: Box::new(Expr::Tuple(ExprTuple {
        attrs:       Vec::new(),
        paren_token: token::Paren::default(),
        elems:       Punctuated::new(),
      })),
    },
    (Shape::Unit, false) => {
      let message = "Refusing to derive a positional item for (), you can fix this by either adding a short/long name or making it \
                     positional explicitly";
      return Err(Error::new(ty.span(), message));
    }
    (Shape::Optional(_) | Shape::Multiple(_) | Shape::Direct(_), true) => ir::Consumer::Argument {
      ty:      None,
      metavar: ir::Metavar::Default,
    },
    (Shape::Optional(_) | Shape::Multiple(_) | Shape::Direct(_), false) => ir::Consumer::Positional {
      ty:      None,
      metavar: ir::Metavar::Default,
    },
  };
  Ok(Consumer {
    span:   ty.span(),
    syntax: ConsumerSyntax::Written(Box::new(consumer)),
  })
}

/// Parse into the type of the field unless the annotation names another one.
#[allow(
  clippy::single_call_fn,
  reason = "only three consumers carry a type, and filling it in must leave every other consumer untouched"
)]
fn with_field_type(mut consumer: ir::Consumer, field_type: &Type) -> ir::Consumer {
  if let ir::Consumer::Argument {
    ref mut ty, ..
  }
  | ir::Consumer::Positional {
    ref mut ty, ..
  }
  | ir::Consumer::Any {
    ref mut ty, ..
  } = consumer
    && ty.is_none()
  {
    *ty = Shape::of(field_type).into_parsed_type();
  }
  consumer
}

/// Name a field is known by when annotations give none: short for a single letter, long otherwise.
#[allow(
  clippy::single_call_fn,
  reason = "the one-letter rule is the documented default for field names and reads as a rule of its own"
)]
fn implicit_name(field: &Ident) -> Name {
  let span = field.span();
  if field.to_string().chars().count() == 1 {
    Name::Short {
      name: None,
      span,
    }
  } else {
    Name::Long {
      name: None,
      span,
    }
  }
}

/// `optional` or `many` that an `Option` or a `Vec` field implies. Explicit type-changing calls and
/// consumers that already produce the whole field turn this off.
#[allow(
  clippy::single_call_fn,
  reason = "the conditions that turn implicit calls off are easier to check against the documentation in one place"
)]
fn implicit_call(consumer: &ir::Consumer, calls: &[ir::Post], ty: &Type) -> Option<ir::Post> {
  if matches!(*consumer, ir::Consumer::External(_) | ir::Consumer::Pure(_)) || calls.iter().any(|call| matches!(*call, ir::Post::Parse(_)))
  {
    return None;
  }
  match Shape::of(ty) {
    Shape::Optional(_) => Some(ir::Post::Parse(ir::PostParse::Optional)),
    Shape::Multiple(_) => Some(ir::Post::Parse(ir::PostParse::Many)),
    Shape::Bool | Shape::Unit | Shape::Direct(_) => None,
  }
}

/// Lower a single enum variant.
#[allow(
  clippy::single_call_fn,
  reason = "a variant resolves its own names, command and docs before the enum combines it with its siblings"
)]
fn lower_variant(raw: RawVariant, enum_name: &Ident) -> Result<ir::EnumBranch> {
  let RawVariant {
    ident,
    fields: raw_fields,
    annotations,
    docs,
  } = raw;
  let mut fields = lower_fields(raw_fields)?;
  let mut calls = Vec::new();
  let mut fallback_usage = false;
  for attr in annotations.attrs {
    match attr {
      VariantAttr::Command(name) => {
        select_by_command(&mut fields);
        calls.push(ir::VariantCall::Command {
          name:    name.unwrap_or_else(|| long_name(&ident, ident.span())),
          options: VecDeque::new(),
        });
      }
      VariantAttr::FallbackUsage => fallback_usage = true,
      VariantAttr::Name(name) => {
        let resolved = name.resolve(Some(&ident))?;
        if let ir::Fields::Unit {
          ref mut names, ..
        } = fields
        {
          names.push(resolved);
        }
      }
      VariantAttr::Option(option) => {
        if let Some(options) = calls.iter_mut().find_map(ir::VariantCall::options_mut) {
          options.push_front(option);
        }
      }
      VariantAttr::Call(call) => calls.push(call),
    }
  }

  add_implicit_name(&mut fields, &ident);
  if let Some(options) = calls.iter_mut().rev().find_map(ir::VariantCall::options_mut) {
    add_variant_docs(options, fallback_usage, docs);
  } else if let ir::Fields::Unit {
    ref mut help, ..
  } = fields
  {
    *help = docs.map(Help::from);
  } else {
    // docs of a variant with fields have no place in the help message
  }

  Ok(ir::EnumBranch {
    branch: ir::Branch {
      enum_name: Some(enum_name.clone()),
      ident,
      fields,
    },
    calls,
  })
}

/// Put the doc comment of a command variant in front of its explicit configuration.
#[allow(
  clippy::single_call_fn,
  reason = "the generated order of footer, header and description is part of the token contract and is produced back to front"
)]
fn add_variant_docs(options: &mut VecDeque<ir::VariantOption>, fallback_usage: bool, docs: Option<String>) {
  if fallback_usage {
    options.push_front(ir::VariantOption::FallbackUsage);
  }
  let Some(text) = docs else {
    return;
  };
  let sections = DocSections::split(&text);
  if let Some(descr) = sections.descr {
    options.push_front(ir::VariantOption::Descr(Help::from(descr)));
  }
  if let Some(header) = sections.header {
    options.push_front(ir::VariantOption::Header(Help::from(header)));
  }
  if let Some(footer) = sections.footer {
    options.push_front(ir::VariantOption::Footer(Help::from(footer)));
  }
}

/// These tests pin the *resolved* shape produced by `parse → lower`: consumer inference, implicit
/// `optional`/`many`, the order of names, external-name derivation, metavars and mode defaults.
#[cfg(test)]
mod golden_ir {
  use proc_macro2::Ident;
  use proc_macro2::Span;
  use proc_macro2::TokenStream;
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;
  use syn::Error;
  use syn::Expr;
  use syn::ExprLit;
  use syn::Lit;
  use syn::LitStr;
  use syn::Type;
  use syn::TypePath;

  use super::Help;
  use super::ir;
  use super::lower;
  use crate::derive::parse::parse;

  /// Part of a lowered declaration, or the diagnostic that rejected it.
  type Lowered<T> = Result<T, String>;

  /// Outcome of comparing part of a lowered declaration with its expectation.
  type LoweredCheck<T> = Result<(), ComparisonFailure<Lowered<T>, Lowered<T>>>;

  /// Lower a declaration and keep the part under test.
  fn lowered<T>(declaration: TokenStream, part: impl FnOnce(ir::Top) -> T) -> Lowered<T> {
    parse(declaration)
      .and_then(lower)
      .map(part)
      .map_err(|error: Error| error.to_string())
  }

  /// Require a struct to lower to a single field.
  fn ensure_field(declaration: TokenStream, expected: ir::Field) -> LoweredCheck<Vec<ir::Field>> {
    let fields = lowered(declaration, |top| match top.body {
      ir::Body::Single(ir::Branch {
        fields: ir::Fields::Named(fields) | ir::Fields::Unnamed(fields),
        ..
      }) => fields,
      ir::Body::Single(_) | ir::Body::Alternatives(_) => Vec::new(),
    });
    ensure_eq(fields, Ok(vec![expected]), "the struct lowers to the expected field").map(drop)
  }

  /// An identifier without a source position.
  fn ident(name: &str) -> Ident {
    Ident::new(name, Span::call_site())
  }

  /// A string literal without a source position.
  fn literal(text: &str) -> LitStr {
    LitStr::new(text, Span::call_site())
  }

  /// A type that is a single identifier.
  fn plain_type(name: &str) -> Type {
    Type::Path(TypePath {
      attrs: Vec::new(),
      qself: None,
      path:  ident(name).into(),
    })
  }

  /// A field that parses `--name=ARG` into `ty`.
  fn long_argument(name: &str, ty: &str) -> ir::Field {
    ir::Field {
      name:     Some(ident(name)),
      names:    vec![ir::StrictName::Long(literal(name))],
      consumer: ir::Consumer::Argument {
        ty:      Some(plain_type(ty)),
        metavar: ir::Metavar::Default,
      },
      postpr:   Vec::new(),
      help:     None,
    }
  }

  #[test]
  fn named_string_infers_long_argument() -> LoweredCheck<Vec<ir::Field>> {
    ensure_field(quote! { struct Opts { name: String } }, long_argument("name", "String"))
  }

  #[test]
  fn optional_inserts_implicit_optional() -> LoweredCheck<Vec<ir::Field>> {
    ensure_field(quote! { struct Opts { name: Option<String> } }, ir::Field {
      postpr: vec![ir::Post::Parse(ir::PostParse::Optional)],
      ..long_argument("name", "String")
    })
  }

  #[test]
  fn vec_inserts_implicit_many() -> LoweredCheck<Vec<ir::Field>> {
    ensure_field(quote! { struct Opts { items: Vec<u32> } }, ir::Field {
      postpr: vec![ir::Post::Parse(ir::PostParse::Many)],
      ..long_argument("items", "u32")
    })
  }

  #[test]
  fn named_bool_infers_switch() -> LoweredCheck<Vec<ir::Field>> {
    ensure_field(quote! { struct Opts { verbose: bool } }, ir::Field {
      consumer: ir::Consumer::Switch,
      ..long_argument("verbose", "bool")
    })
  }

  #[test]
  fn unnamed_field_infers_positional() -> LoweredCheck<Vec<ir::Field>> {
    ensure_field(quote! { struct Opts(String); }, ir::Field {
      name:     None,
      names:    Vec::new(),
      consumer: ir::Consumer::Positional {
        ty:      Some(plain_type("String")),
        metavar: ir::Metavar::Default,
      },
      postpr:   Vec::new(),
      help:     None,
    })
  }

  #[test]
  fn env_and_naming_split() -> LoweredCheck<Vec<ir::Field>> {
    let declaration = quote! {
        struct Opts {
            #[bpaf(env("HOME_DIR"), long("dir"))]
            dir: String,
        }
    };
    let variable = Expr::Lit(ExprLit {
      attrs: Vec::new(),
      lit:   Lit::Str(literal("HOME_DIR")),
    });
    ensure_field(declaration, ir::Field {
      names: vec![ir::StrictName::Long(literal("dir")), ir::StrictName::Env(Box::new(variable))],
      ..long_argument("dir", "String")
    })
  }

  #[test]
  fn external_name_derived_from_field() -> LoweredCheck<Vec<ir::Field>> {
    let declaration = quote! {
        struct Opts {
            #[bpaf(external)]
            config: Config,
        }
    };
    ensure_field(declaration, ir::Field {
      names: Vec::new(),
      consumer: ir::Consumer::External(ident("config").into()),
      ..long_argument("config", "Config")
    })
  }

  #[test]
  fn explicit_metavar_is_given() -> LoweredCheck<Vec<ir::Field>> {
    let declaration = quote! {
        struct Opts {
            #[bpaf(argument("FILE"))]
            path: String,
        }
    };
    ensure_field(declaration, ir::Field {
      consumer: ir::Consumer::Argument {
        ty:      Some(plain_type("String")),
        metavar: ir::Metavar::Given(literal("FILE")),
      },
      ..long_argument("path", "String")
    })
  }

  #[test]
  fn command_name_defaulted_from_type() -> LoweredCheck<Option<LitStr>> {
    let declaration = quote! {
        #[bpaf(command)]
        struct DoThing {
            #[bpaf(short)]
            x: u32,
        }
    };
    let name = lowered(declaration, |top| match top.mode {
      ir::Mode::Command {
        name, ..
      } => Some(name),
      ir::Mode::Options {
        ..
      }
      | ir::Mode::Parser {
        ..
      } => None,
    });
    ensure_eq(name, Ok(Some(literal("do-thing"))), "the type names its command").map(drop)
  }

  #[test]
  fn options_doc_becomes_descr() -> LoweredCheck<Option<Help>> {
    let declaration = quote! {
        #[doc = " a tool"]
        #[bpaf(options)]
        struct Opts {
            #[bpaf(short)]
            x: u32,
        }
    };
    let descr = lowered(declaration, |top| match top.mode {
      ir::Mode::Options {
        options, ..
      } => options.descr,
      ir::Mode::Command {
        ..
      }
      | ir::Mode::Parser {
        ..
      } => None,
    });
    ensure_eq(descr, Ok(Some(Help::from("a tool".to_owned()))), "docs describe the options").map(drop)
  }

  #[test]
  fn top_level_start_adjacent_is_recorded() -> LoweredCheck<Option<ir::Adjacency>> {
    let declaration = quote! {
        #[bpaf(start_adjacent, adjacent)]
        struct Group {
            #[bpaf(short('a'))]
            a: (),
        }
    };
    ensure_eq(
      lowered(declaration, |top| top.adjacency),
      Ok(Some(ir::Adjacency::StartAdjacent)),
      "the left-anchored form wins over a plain `adjacent`",
    )
    .map(drop)
  }
}
