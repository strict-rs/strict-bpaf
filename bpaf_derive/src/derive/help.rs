use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::Expr;
use syn::ExprLit;
use syn::Lit;
use syn::LitStr;
use syn::Result;
use syn::parse::Parse;
use syn::parse::ParseStream;

/// Help text attached to a generated parser: an expression from an annotation, or a doc comment as
/// a string literal.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Help(Box<Expr>);

impl From<String> for Help {
  fn from(docs: String) -> Self {
    Self(Box::new(Expr::Lit(ExprLit {
      attrs: Vec::new(),
      lit:   Lit::Str(LitStr::new(&docs, Span::call_site())),
    })))
  }
}

impl ToTokens for Help {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    self.0.to_tokens(tokens);
  }
}

impl Parse for Help {
  fn parse(input: ParseStream<'_>) -> Result<Self> {
    input.parse().map(Self)
  }
}
