use proc_macro2::Ident;
use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::ToTokens as _;
use syn::ItemFn;
use syn::ItemUse;
use syn::Path;
use syn::Result;
use syn::UsePath;
use syn::UseRename;
use syn::UseTree;
use syn::parse2;
use syn::token;
use syn::visit_mut;
use syn::visit_mut::VisitMut;

/// Replace `::bpaf` with `target` throughout a generated function, including the expressions copied
/// into it from annotations.
#[allow(
  clippy::single_call_fn,
  reason = "reparsing generated tokens is needed only for a custom crate path and can fail, unlike code generation itself"
)]
pub(super) fn rewrite(generated: TokenStream, target: Path) -> Result<TokenStream> {
  let mut function = parse2::<ItemFn>(generated)?;
  CratePath {
    target,
  }
  .visit_item_fn_mut(&mut function);
  Ok(function.into_token_stream())
}

/// Visitor that replaces `::bpaf` with another path.
struct CratePath {
  /// Path to use instead.
  target: Path,
}

impl CratePath {
  /// Put every segment of the target but the last `skip` in front of `tree`.
  fn prefix(&self, skip: usize, tree: UseTree) -> UseTree {
    self.target.segments.iter().rev().skip(skip).fold(tree, |inner, segment| {
      UseTree::Path(UsePath {
        ident:        segment.ident.clone(),
        colon2_token: token::PathSep::default(),
        tree:         Box::new(inner),
      })
    })
  }

  /// Import the target itself under the name `rename`.
  fn import_as(&self, rename: Ident) -> Option<UseTree> {
    let last = self.target.segments.last()?;
    Some(self.prefix(
      1,
      UseTree::Rename(UseRename {
        ident: last.ident.clone(),
        as_token: token::As::default(),
        rename,
      }),
    ))
  }
}

impl VisitMut for CratePath {
  fn visit_path_mut(&mut self, path: &mut Path) {
    if path.leading_colon.is_some() && path.segments.first().is_some_and(|segment| segment.ident == "bpaf") {
      path.leading_colon = self.target.leading_colon;
      path.segments = self
        .target
        .segments
        .iter()
        .chain(path.segments.iter().skip(1))
        .cloned()
        .collect();
    }
    visit_mut::visit_path_mut(self, path);
  }

  fn visit_item_use_mut(&mut self, import: &mut ItemUse) {
    if import.leading_colon.is_some() {
      let replaced = match import.tree {
        UseTree::Path(ref path) if path.ident == "bpaf" => Some(self.prefix(0, (*path.tree).clone())),
        UseTree::Name(ref name) if name.ident == "bpaf" => self.import_as(Ident::new("bpaf", Span::call_site())),
        UseTree::Rename(ref rename) if rename.ident == "bpaf" => self.import_as(rename.rename.clone()),
        UseTree::Path(_) | UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) | UseTree::Group(_) => None,
      };
      if let Some(tree) = replaced {
        import.leading_colon = self.target.leading_colon;
        import.tree = tree;
      }
    }
    visit_mut::visit_item_use_mut(self, import);
  }
}

#[cfg(test)]
mod tests {
  use quote::quote;
  use syn::parse::Parser as _;

  use super::rewrite;
  use crate::derive::expansion::ExpansionCheck;
  use crate::derive::expansion::ensure_generates;
  use crate::derive::utils::parse_arg;

  #[test]
  fn replaces_every_reference_to_the_crate() -> ExpansionCheck {
    let generated = quote! {
        fn opts() {
            use ::bpaf::Parser;
            use ::bpaf;
            use ::bpaf as parser;
            ::bpaf::pure(::bpaf::doc::Doc::default)
        }
    };
    let expected = quote! {
        fn opts() {
            use ::indirector::reexport::Parser;
            use ::indirector::reexport as bpaf;
            use ::indirector::reexport as parser;
            ::indirector::reexport::pure(::indirector::reexport::doc::Doc::default)
        }
    };
    let target = parse_arg.parse2(quote!((::indirector::reexport)));
    ensure_generates(target.and_then(|path| rewrite(generated, path)), &expected)
  }

  #[test]
  fn keeps_unrelated_paths() -> ExpansionCheck {
    let generated = quote! {
        fn opts() {
            use bpaf::Parser;
            use ::std::fmt;
            use ::{bpaf::Parser, std::fs};
            bpaf::pure(::std::string::String::new)
        }
    };
    let target = parse_arg.parse2(quote!((::indirector::bpaf)));
    ensure_generates(target.and_then(|path| rewrite(generated.clone(), path)), &generated)
  }
}
