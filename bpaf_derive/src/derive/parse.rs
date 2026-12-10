//! Stage A: `DeriveInput` to the **raw** tree, which is unresolved and keeps its spans.
//!
//! darling ([`ast::Data`], [`FromField`], [`FromVariant`]) recovers the outer shape (struct or
//! enum, the fields and variants) and forwards the attributes. The ordered, mode-sensitive
//! `#[bpaf(...)]` grammar is parsed by [`FieldAttrs`], [`TopInfo`] and [`VariantAttrs`].
//!
//! Nothing here is resolved: defaulting, name inference, implicit `optional`/`many` and validation
//! all happen in `lower`.

use darling::FromField;
use darling::FromVariant;
use darling::ast;
use proc_macro2::Ident;
use proc_macro2::TokenStream;
use syn::Attribute;
use syn::DeriveInput;
use syn::Error;
use syn::Result;
use syn::Type;
use syn::Visibility;
use syn::parse2;

use super::attrs::FieldAttrs;
use super::attrs::parse_bpaf_doc_attrs;
use super::td::TopInfo;
use super::td::VariantAttrs;

/// Raw top-level item.
#[derive(Debug)]
pub(super) struct RawTop {
  /// Type the parser produces.
  pub(super) ty:          Ident,
  /// Visibility of that type.
  pub(super) vis:         Visibility,
  /// Annotations of the type.
  pub(super) annotations: TopInfo,
  /// Doc comment of the type.
  pub(super) docs:        Option<String>,
  /// Its fields or variants.
  pub(super) body:        RawBody,
}

/// The fields of a struct or the variants of an enum.
#[derive(Debug)]
pub(super) enum RawBody {
  /// A struct.
  Struct(RawFields),
  /// An enum.
  Enum(Vec<RawVariant>),
}

/// The fields of a struct or a variant.
#[derive(Debug)]
pub(super) enum RawFields {
  /// `{ a: A, b: B }`
  Named(Vec<RawField>),
  /// `(A, B)`
  Unnamed(Vec<RawField>),
  /// No fields and no delimiters.
  Unit,
}

/// A single field.
#[derive(Debug)]
pub(super) struct RawField {
  /// Field name, absent in tuple constructors.
  pub(super) name:        Option<Ident>,
  /// Field type.
  pub(super) ty:          Type,
  /// Annotations of the field.
  pub(super) annotations: FieldAttrs,
  /// Doc comment of the field.
  pub(super) docs:        Option<String>,
}

/// A single enum variant.
#[derive(Debug)]
pub(super) struct RawVariant {
  /// Variant name.
  pub(super) ident:       Ident,
  /// Its fields.
  pub(super) fields:      RawFields,
  /// Annotations of the variant.
  pub(super) annotations: VariantAttrs,
  /// Doc comment of the variant.
  pub(super) docs:        Option<String>,
}

/// Outer shape of a field.
#[derive(FromField)]
#[darling(forward_attrs)]
struct FieldReceiver {
  /// Field name.
  ident: Option<Ident>,
  /// Field type.
  ty:    Type,
  /// Attributes of the field.
  attrs: Vec<Attribute>,
}

/// Outer shape of a variant.
#[derive(FromVariant)]
#[darling(forward_attrs)]
struct VariantReceiver {
  /// Variant name.
  ident:  Ident,
  /// Variant fields.
  fields: ast::Fields<FieldReceiver>,
  /// Attributes of the variant.
  attrs:  Vec<Attribute>,
}

/// Parse a derive input into the raw tree.
#[allow(
  clippy::single_call_fn,
  reason = "the raw tree is a pipeline stage of its own, which the lowering tests run without generating code"
)]
pub(super) fn parse(input: TokenStream) -> Result<RawTop> {
  let top = parse2::<DeriveInput>(input)?;
  let shape = ast::Data::<VariantReceiver, FieldReceiver>::try_from(&top.data);
  let (annotations, docs) = parse_bpaf_doc_attrs(&top.attrs)?;
  let body = match shape.map_err(|error| Error::new(error.span(), error.to_string()))? {
    ast::Data::Struct(fields) => RawBody::Struct(raw_fields(fields)?),
    ast::Data::Enum(variants) => {
      let parsed = variants.into_iter().map(|variant| {
        let (attrs, variant_docs) = parse_bpaf_doc_attrs(&variant.attrs)?;
        Ok(RawVariant {
          ident:       variant.ident,
          fields:      raw_fields(variant.fields)?,
          annotations: attrs,
          docs:        variant_docs,
        })
      });
      RawBody::Enum(parsed.collect::<Result<_>>()?)
    }
  };
  Ok(RawTop {
    ty: top.ident,
    vis: top.vis,
    annotations,
    docs,
    body,
  })
}

/// Parse the annotations of every field.
fn raw_fields(fields: ast::Fields<FieldReceiver>) -> Result<RawFields> {
  let parsed = fields.fields.into_iter().map(|field| {
    let (annotations, docs) = parse_bpaf_doc_attrs(&field.attrs)?;
    Ok(RawField {
      name: field.ident,
      ty: field.ty,
      annotations,
      docs,
    })
  });
  Ok(match fields.style {
    ast::Style::Unit => RawFields::Unit,
    ast::Style::Tuple => RawFields::Unnamed(parsed.collect::<Result<_>>()?),
    ast::Style::Struct => RawFields::Named(parsed.collect::<Result<_>>()?),
  })
}
