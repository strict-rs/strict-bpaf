use syn::GenericArgument;
use syn::PathArguments;
use syn::Type;

/// Field type shapes that select implicit consumers and calls.
#[derive(Debug)]
pub(super) enum Shape {
  /// `Option<T>`
  Optional(Type),
  /// `Vec<T>`
  Multiple(Type),
  /// `bool`
  Bool,
  /// `()`
  Unit,
  /// Any other type.
  Direct(Type),
}

impl Shape {
  /// Classify a type by its syntax: aliases are not resolved.
  pub(super) fn of(ty: &Type) -> Self {
    Self::special(ty).unwrap_or_else(|| Self::Direct(ty.clone()))
  }

  /// Type parsed from a single argument, when there is one.
  pub(super) fn into_parsed_type(self) -> Option<Type> {
    match self {
      Self::Optional(ty) | Self::Multiple(ty) | Self::Direct(ty) => Some(ty),
      Self::Bool | Self::Unit => None,
    }
  }

  /// Recognize the types that are not parsed as a plain value.
  #[allow(
    clippy::single_call_fn,
    reason = "type recognition leaves early with `?` while `of` supplies the shape of everything it does not recognize"
  )]
  fn special(ty: &Type) -> Option<Self> {
    if let Type::Tuple(ref tuple) = *ty {
      return tuple.elems.is_empty().then_some(Self::Unit);
    }
    let Type::Path(ref path) = *ty else {
      return None;
    };
    let last = path.path.segments.last()?;
    match last.ident.to_string().as_str() {
      "Vec" => only_argument(&last.arguments).map(Self::Multiple),
      "Option" => only_argument(&last.arguments).map(Self::Optional),
      "bool" => Some(Self::Bool),
      _ => None,
    }
  }
}

/// The type in `<T>` when it is the only generic argument.
fn only_argument(arguments: &PathArguments) -> Option<Type> {
  let PathArguments::AngleBracketed(ref generics) = *arguments else {
    return None;
  };
  let GenericArgument::Type(ref ty) = *generics.args.first()? else {
    return None;
  };
  (generics.args.len() == 1).then(|| ty.clone())
}
