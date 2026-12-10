//! Stage C: `ToTokens` for the resolved tree.
//!
//! This stage cannot fail: the `ir` is fully resolved, so there is nothing left to validate or
//! default. The emitted tokens are a contract; `top_tests` and `field_tests` pin them.

use proc_macro2::Ident;
use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::ToTokens;
use quote::format_ident;
use quote::quote;
use syn::Type;

use super::ir::Adjacency;
use super::ir::Body;
use super::ir::Branch;
use super::ir::CommandDetails;
use super::ir::Consumer;
use super::ir::EnumBranch;
use super::ir::Field;
use super::ir::Fields;
use super::ir::Metavar;
use super::ir::MethodCall;
use super::ir::Mode;
use super::ir::OptionsCfg;
use super::ir::Post;
use super::ir::PostDecor;
use super::ir::PostParse;
use super::ir::StrictName;
use super::ir::Top;
use super::ir::VariantCall;
use super::ir::VariantOption;
use super::ir::Version;

/// `::<T>` for consumers that name the type they parse.
struct TurboFish<'a>(&'a Type);

impl ToTokens for TurboFish<'_> {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let ty = self.0;
    quote!(::<#ty>).to_tokens(tokens);
  }
}

/// Does the generated function call methods of the `Parser` trait? `construct!` imports the trait
/// for its own use.
#[allow(
  clippy::single_call_fn,
  reason = "an import is correct only if it matches every emitted call, so the walk over those calls is stated once and by itself"
)]
fn calls_parser_methods(top: &Top) -> bool {
  let in_fields = |branch: &Branch| match branch.fields {
    Fields::Named(ref fields) | Fields::Unnamed(ref fields) => {
      fields.iter().flat_map(|field| &field.postpr).any(MethodCall::is_parser_method)
    }
    Fields::Unit {
      ..
    }
    | Fields::Pure => false,
  };
  let in_body = || match top.body {
    Body::Single(ref branch) => in_fields(branch),
    Body::Alternatives(ref branches) => branches
      .iter()
      .any(|variant| variant.calls.iter().any(MethodCall::is_parser_method) || in_fields(&variant.branch)),
  };
  match top.mode {
    Mode::Command {
      ..
    }
    | Mode::Options {
      ..
    } => true,
    Mode::Parser {
      ref group_help,
    } => group_help.is_some() || top.boxed || top.attrs.iter().any(MethodCall::is_parser_method) || in_body(),
  }
}

impl ToTokens for Top {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let Self {
      ref ty,
      ref vis,
      ref generate,
      ref body,
      ref mode,
      boxed,
      adjacency,
      ref attrs,
      bpaf_path: _,
    } = *self;
    let import = calls_parser_methods(self).then(|| {
      quote!(
        use ::bpaf::Parser;
      )
    });
    let boxed_call = boxed.then(|| quote!(.boxed()));
    let (output, chain) = match *mode {
      Mode::Command {
        ref name,
        ref details,
        ref options,
      } => (
        quote!(impl ::bpaf::Parser<#ty>),
        quote!(#body #(.#attrs)* .to_options() #options .command(#name) #details #adjacency #boxed_call),
      ),
      Mode::Options {
        ref cargo_helper,
        ref options,
      } => {
        let parser = cargo_helper
          .as_ref()
          .map_or_else(|| quote!(#body), |cargo| quote!(::bpaf::cargo_helper(#cargo, #body)));
        (
          quote!(::bpaf::OptionParser<#ty>),
          quote!(#parser #(.#attrs)* .to_options() #options),
        )
      }
      Mode::Parser {
        ref group_help,
      } => {
        let help = group_help.iter();
        (
          quote!(impl ::bpaf::Parser<#ty>),
          quote!(#body #adjacency #(.group_help(#help))* #(.#attrs)* #boxed_call),
        )
      }
    };
    quote! {
        #[doc(hidden)]
        #vis fn #generate() -> #output {
            #import
            #chain
        }
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for Adjacency {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Adjacent => quote!(.adjacent()),
      Self::StartAdjacent => quote!(.start_adjacent()),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for OptionsCfg {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let fallback_usage = self.fallback_usage.then(|| quote!(.fallback_to_usage()));
    let version = self.version.iter();
    let descr = self.descr.iter();
    let header = self.header.iter();
    let footer = self.footer.iter();
    let usage = self.usage.iter();
    let max_width = self.max_width.iter();
    quote! {
        #fallback_usage
        #(.version(#version))*
        #(.descr(#descr))*
        #(.header(#header))*
        #(.footer(#footer))*
        #(.usage(#usage))*
        #(.max_width(#max_width))*
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for Version {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Package => quote!(env!("CARGO_PKG_VERSION")).to_tokens(tokens),
      Self::Given(ref version) => version.to_tokens(tokens),
    }
  }
}

impl ToTokens for CommandDetails {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let short = &self.short;
    let long = &self.long;
    let help = self.help.iter();
    quote!(#(.short(#short))* #(.long(#long))* #(.help(#help))*).to_tokens(tokens);
  }
}

impl ToTokens for Body {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Single(ref branch) => branch.to_tokens(tokens),
      Self::Alternatives(ref branches) => {
        if let [ref branch] = *branches.as_slice() {
          branch.to_tokens(tokens);
          return;
        }
        let names = (0..branches.len()).map(|n| format_ident!("alt{n}")).collect::<Vec<_>>();
        quote! {{
            #( let #names = #branches; )*
            ::bpaf::construct!([ #( #names, )* ])
        }}
        .to_tokens(tokens);
      }
    }
  }
}

impl ToTokens for EnumBranch {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let Self {
      ref branch,
      ref calls,
    } = *self;
    quote!(#branch #(.#calls)*).to_tokens(tokens);
  }
}

impl ToTokens for Branch {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let ident = &self.ident;
    let prefix = self.enum_name.iter();
    let constructor = quote!(#(#prefix ::)* #ident);
    match self.fields {
      Fields::Named(ref fields) => {
        let names = bindings(fields);
        build(fields, &names, &quote!(#constructor { #( #names , )* }))
      }
      Fields::Unnamed(ref fields) => {
        let names = bindings(fields);
        build(fields, &names, &quote!(#constructor ( #( #names , )* )))
      }
      Fields::Unit {
        ref names,
        ref help,
      } => {
        let text = help.iter();
        quote!(::bpaf:: #( #names .)* #(help(#text).)* req_flag(#constructor))
      }
      Fields::Pure => quote!(::bpaf::pure(#constructor)),
    }
    .to_tokens(tokens);
  }
}

/// Local variables for the field parsers: the field name, or `f{index}` in a tuple constructor.
fn bindings(fields: &[Field]) -> Vec<Ident> {
  fields
    .iter()
    .enumerate()
    .map(|(n, field)| {
      field
        .name
        .clone()
        .unwrap_or_else(|| format_ident!("f{n}", span = Span::call_site()))
    })
    .collect()
}

/// Bind the field parsers and combine them into `construction`, which is already complete when
/// there are no fields.
fn build(fields: &[Field], names: &[Ident], construction: &TokenStream) -> TokenStream {
  if fields.is_empty() {
    quote!(::bpaf::pure(#construction))
  } else {
    quote! {{
        #( let #names = #fields; )*
        ::bpaf::construct!(#construction)
    }}
  }
}

impl ToTokens for Field {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let Self {
      name: _,
      ref names,
      ref consumer,
      ref postpr,
      ref help,
    } = *self;
    let text = help.iter();
    match *consumer {
      Consumer::Switch
      | Consumer::Flag {
        ..
      }
      | Consumer::ReqFlag {
        ..
      }
      | Consumer::Argument {
        ..
      } => quote!(::bpaf:: #( #names .)* #(help(#text).)* #consumer #(.#postpr)*),
      Consumer::Any {
        ..
      }
      | Consumer::Positional {
        ..
      } => quote!(#( #names .)* #consumer #(.help(#text))* #(.#postpr)*),
      Consumer::External(_) | Consumer::Pure(_) | Consumer::PureWith(_) => quote!(#( #names .)* #consumer #(.#postpr)*),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for Consumer {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Switch => quote!(switch()),
      Self::Flag {
        ref present,
        ref absent,
      } => quote!(flag(#present, #absent)),
      Self::ReqFlag {
        ref present,
      } => quote!(req_flag(#present)),
      Self::Any {
        ref ty,
        ref metavar,
        ref check,
      } => {
        let generics = ty.iter();
        quote!(::bpaf::any #(::<#generics, _, _>)* (#metavar, #check))
      }
      Self::Argument {
        ref ty,
        ref metavar,
      } => {
        let generics = ty.as_ref().map(TurboFish);
        quote!(argument #generics(#metavar))
      }
      Self::Positional {
        ref ty,
        ref metavar,
      } => {
        let generics = ty.as_ref().map(TurboFish);
        quote!(::bpaf::positional #generics(#metavar))
      }
      Self::External(ref path) => quote!(#path()),
      Self::Pure(ref expr) => quote!(::bpaf::pure(#expr)),
      Self::PureWith(ref expr) => quote!(::bpaf::pure_with(#expr)),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for Metavar {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Given(ref metavar) => metavar.to_tokens(tokens),
      Self::Default => "ARG".to_tokens(tokens),
    }
  }
}

impl ToTokens for StrictName {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Short(ref name) => quote!(short(#name)),
      Self::Long(ref name) => quote!(long(#name)),
      Self::Env(ref name) => quote!(env(#name)),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for Post {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Parse(ref call) => call.to_tokens(tokens),
      Self::Decor(ref call) => call.to_tokens(tokens),
    }
  }
}

impl ToTokens for PostParse {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Adjacent => quote!(adjacent()),
      Self::StartAdjacent => quote!(start_adjacent()),
      Self::Catch => quote!(catch()),
      Self::Many => quote!(many()),
      Self::Collect => quote!(collect()),
      Self::Count => quote!(count()),
      Self::Some(ref message) => quote!(some(#message)),
      Self::Map(ref function) => quote!(map(#function)),
      Self::Optional => quote!(optional()),
      Self::Parse(ref function) => quote!(parse(#function)),
      Self::Strict => quote!(strict()),
      Self::NonStrict => quote!(non_strict()),
      Self::Anywhere => quote!(anywhere()),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for PostDecor {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Complete(ref function) => quote!(complete(#function)),
      Self::CompleteGroup(ref group) => quote!(group(#group)),
      Self::CompleteShell(ref completion) => quote!(complete_shell(#completion)),
      Self::DebugFallback => quote!(debug_fallback()),
      Self::DisplayFallback => quote!(display_fallback()),
      Self::FormatFallback(ref formatter) => quote!(format_fallback(#formatter)),
      Self::Fallback(ref fallback) => quote!(fallback(#fallback)),
      Self::FallbackWith(ref function) => quote!(fallback_with(#function)),
      Self::Last => quote!(last()),
      Self::GroupHelp(ref doc) => quote!(group_help(#doc)),
      Self::Guard(ref check, ref message) => quote!(guard(#check, #message)),
      Self::Hide => quote!(hide()),
      Self::CustomUsage(ref usage) => quote!(custom_usage(#usage)),
      Self::HideUsage => quote!(hide_usage()),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for VariantCall {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::Command {
        ref name,
        ref options,
      } => {
        let configuration = options.iter();
        quote!(to_options() #(.#configuration)* .command(#name))
      }
      Self::CommandShort(ref name) => quote!(short(#name)),
      Self::CommandLong(ref name) => quote!(long(#name)),
      Self::Adjacent => quote!(adjacent()),
      Self::Hide => quote!(hide()),
    }
    .to_tokens(tokens);
  }
}

impl ToTokens for VariantOption {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match *self {
      Self::FallbackUsage => quote!(fallback_to_usage()),
      Self::Descr(ref text) => quote!(descr(#text)),
      Self::Header(ref text) => quote!(header(#text)),
      Self::Footer(ref text) => quote!(footer(#text)),
      Self::Usage(ref usage) => quote!(usage(#usage)),
    }
    .to_tokens(tokens);
  }
}
