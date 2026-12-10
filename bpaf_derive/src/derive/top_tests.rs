//! Tokens generated for a whole type.

use proc_macro2::TokenStream;
use quote::quote;

use super::expansion::ExpansionCheck;
use super::expansion::ensure_generates;
use super::expansion::ensure_rejected;
use crate::ParserExpansion as _;

/// Require `declaration` to generate the function `signature` with this `body`.
fn ensure_function(declaration: TokenStream, signature: &TokenStream, body: &TokenStream) -> ExpansionCheck {
  let expected = quote! {
      #[doc(hidden)]
      #signature {
          #body
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

/// Require a struct with the switch `--verbose` and `annotations` to generate `chain`, which gets
/// the parser of the fields.
fn ensure_switch_options(annotations: &TokenStream, chain: impl FnOnce(TokenStream) -> TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(#annotations)]
      struct Opts {
          verbose: bool
      }
  };
  let options = chain(quote! {{
      let verbose = ::bpaf::long("verbose").switch();
      ::bpaf::construct!(Opts { verbose, })
  }});
  let body = quote! {
      use ::bpaf::Parser;
      #options
  };
  ensure_function(declaration, &quote!(fn opts() -> ::bpaf::OptionParser<Opts>), &body)
}

/// Require the `declaration` of a struct without fields to generate the function `signature` with
/// `calls` after `to_options()`.
fn ensure_fieldless(declaration: TokenStream, signature: &TokenStream, constructor: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let body = quote! {
      use ::bpaf::Parser;
      ::bpaf::pure(#constructor).to_options() #calls
  };
  ensure_function(declaration, signature, &body)
}

/// Require `struct Opt {}` with the `options` in `attributes` to generate `calls` after
/// `to_options()`.
fn ensure_empty_options(attributes: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #attributes
      struct Opt {}
  };
  ensure_fieldless(declaration, &quote!(fn opt() -> ::bpaf::OptionParser<Opt>), &quote!(Opt {}), calls)
}

/// Require `struct Opt;` with the `command` in `attributes` to generate `calls` after
/// `to_options()`.
fn ensure_unit_command(attributes: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #attributes
      struct Opt;
  };
  ensure_fieldless(declaration, &quote!(fn opt() -> impl ::bpaf::Parser<Opt>), &quote!(Opt), calls)
}

/// Import a generated function starts with when it calls methods of the `Parser` trait.
fn trait_import() -> TokenStream {
  quote! { use ::bpaf::Parser; }
}

/// Require `struct Foo;` with `attributes` to generate the function `signature` with `calls` after
/// the flag `--foo` and `import` before it.
fn ensure_unit_flag(attributes: &TokenStream, signature: &TokenStream, import: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #attributes
      struct Foo;
  };
  let body = quote! {
      #import
      ::bpaf::long("foo").req_flag(Foo) #calls
  };
  ensure_function(declaration, signature, &body)
}

/// Require the command variant `variant` to show its usage when it gets no arguments.
fn ensure_variant_falls_back_to_usage(variant: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options)]
      enum Lutgen {
          /// descr
          #[bpaf(command, fallback_to_usage)]
          #variant,
      }
  };
  let body = quote! {
      use ::bpaf::Parser;
      ::bpaf::pure(Lutgen::#variant)
          .to_options()
          .descr("descr")
          .fallback_to_usage()
          .command("generate")
          .to_options()
  };
  ensure_function(declaration, &quote!(fn lutgen() -> ::bpaf::OptionParser<Lutgen>), &body)
}

/// Require `declaration` to generate the command `command` with aliases, which produces
/// `constructor`.
fn ensure_aliases(declaration: TokenStream, signature: &TokenStream, constructor: &TokenStream) -> ExpansionCheck {
  let body = quote! {
      use ::bpaf::Parser;
      {
          let i = ::bpaf::short('i').switch();
          ::bpaf::construct!(#constructor { i, })
      }
      .to_options()
      .descr("help")
      .command("command")
      .short('c')
      .long("long")
      .long("long2")
  };
  ensure_function(declaration, signature, &body)
}

/// Require the field annotation `positional` to generate a positional item with this `metavar`.
fn ensure_positional_field(positional: &TokenStream, metavar: &str) -> ExpansionCheck {
  let declaration = quote! {
      struct Options {
          #[bpaf(#positional)]
          path: PathBuf,
      }
  };
  let body = quote! {{
      let path = ::bpaf::positional::<PathBuf>(#metavar);
      ::bpaf::construct!(Options { path, })
  }};
  ensure_function(declaration, &quote!(fn options() -> impl ::bpaf::Parser<Options>), &body)
}

/// Require the field annotation `external` to generate a call to the function `name`.
fn ensure_external_field(external: &TokenStream, name: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options)]
      struct Options {
          #[bpaf(#external, fallback(Action::List))]
          action: Action,
      }
  };
  let body = quote! {
      use ::bpaf::Parser;
      {
          let action = #name().fallback(Action::List);
          ::bpaf::construct!(Options { action, })
      }
      .to_options()
  };
  ensure_function(declaration, &quote!(fn options() -> ::bpaf::OptionParser<Options>), &body)
}

/// Require a struct with two arguments and `attributes` to generate `calls` after the parser of the
/// fields, and `import` before it.
fn ensure_two_arguments(attributes: &TokenStream, import: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #attributes
      struct Opts {
          a: String,
          b: String,
      }
  };
  let body = quote! {
      #import
      {
          let a = ::bpaf::short('a').argument::<String>("ARG");
          let b = ::bpaf::short('b').argument::<String>("ARG");
          ::bpaf::construct!(Opts { a, b, })
      }
      #calls
  };
  ensure_function(declaration, &quote!(fn opts() -> impl ::bpaf::Parser<Opts>), &body)
}

/// Require an enum with documented variants and `attributes` to generate a function that returns
/// `output`, with `calls` after the parser of the variants and `import` before it.
fn ensure_documented_enum(attributes: &TokenStream, output: &TokenStream, import: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #[derive(Debug, Clone, Bpaf)]
      #attributes
      enum Mode {
          /// intel help
          Intel,
          /// att help
          Att,
      }
  };
  let body = quote! {
      #import
      {
          let alt0 = ::bpaf::long("intel").help("intel help").req_flag(Mode::Intel);
          let alt1 = ::bpaf::long("att").help("att help").req_flag(Mode::Att);
          ::bpaf::construct!([alt0, alt1, ])
      }
      #calls
  };
  ensure_function(declaration, &quote!(fn mode() -> #output), &body)
}

/// Require a struct with `path(::indirector::bpaf)` after `mode` to generate a function that
/// returns `output`, with `calls` after the parser of the fields and `import` before it.
fn ensure_custom_path(mode: &TokenStream, output: &TokenStream, import: &TokenStream, calls: &TokenStream) -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(#mode path(::indirector::bpaf))]
      struct Items {
          verbose: bool,
      }
  };
  let body = quote! {
      #import
      {
          let verbose = ::indirector::bpaf::long("verbose").switch();
          ::indirector::bpaf::construct!(Items { verbose, })
      }
      #calls
  };
  ensure_function(declaration, &quote!(fn items() -> #output), &body)
}

#[test]
fn cargo_command_helper() -> ExpansionCheck {
  ensure_switch_options(
    &quote!(options("asm")),
    |fields| quote!(::bpaf::cargo_helper("asm", #fields).to_options()),
  )
}

#[test]
fn fallback_usage_top() -> ExpansionCheck {
  ensure_switch_options(
    &quote!(options, fallback_to_usage),
    |fields| quote!(#fields.to_options().fallback_to_usage()),
  )
}

#[test]
fn fallback_usage_subcommand() -> ExpansionCheck {
  let attributes = quote! {
      /// those are options
      #[bpaf(command, fallback_to_usage)]
  };
  ensure_unit_command(&attributes, &quote!(.fallback_to_usage().descr("those are options").command("opt")))
}

#[test]
fn fallback_usage_needs_options() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(fallback_to_usage)]
      struct Opt;
  };
  ensure_rejected(
    declaration.expand_parser(),
    "This annotation only makes sense in combination with `options` or `command`",
  )
}

#[test]
fn fallback_usage_lut_1() -> ExpansionCheck {
  ensure_variant_falls_back_to_usage(&quote!(Generate))
}

#[test]
fn fallback_usage_lut_2() -> ExpansionCheck {
  ensure_variant_falls_back_to_usage(&quote!(Generate {}))
}

#[test]
fn variant_fallback_usage_needs_command() -> ExpansionCheck {
  let declaration = quote! {
      enum Lutgen {
          #[bpaf(fallback_to_usage)]
          Generate,
      }
  };
  ensure_rejected(
    declaration.expand_parser(),
    "In this context this attribute requires \"command\" annotation",
  )
}

#[test]
fn variant_usage_needs_command() -> ExpansionCheck {
  let declaration = quote! {
      enum Lutgen {
          #[bpaf(usage("custom"))]
          Generate,
      }
  };
  ensure_rejected(
    declaration.expand_parser(),
    "In this context this attribute requires \"command\" annotation",
  )
}

#[test]
fn top_struct_construct() -> ExpansionCheck {
  let declaration = quote! {
      struct Opt { verbose: bool }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> impl ::bpaf::Parser<Opt> {
          {
              let verbose = ::bpaf::long("verbose").switch();
              ::bpaf::construct!(Opt { verbose, })
          }
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn top_enum_construct() -> ExpansionCheck {
  let declaration = quote! {
      enum Opt { Foo { verbose_name: bool }}
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> impl ::bpaf::Parser<Opt> {
          {
              let verbose_name = ::bpaf::long("verbose-name").switch();
              ::bpaf::construct!(Opt::Foo { verbose_name, })
          }
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn field_calls_import_the_trait() -> ExpansionCheck {
  let declaration = quote! {
      enum Opt { Foo { name: Option<String> }, Bar }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> impl ::bpaf::Parser<Opt> {
          use ::bpaf::Parser;
          {
              let alt0 = {
                  let name = ::bpaf::long("name").argument::<String>("ARG").optional();
                  ::bpaf::construct!(Opt::Foo { name, })
              };
              let alt1 = ::bpaf::long("bar").req_flag(Opt::Bar);
              ::bpaf::construct!([alt0, alt1,])
          }
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn top_struct_options1() -> ExpansionCheck {
  let attributes = quote! {
      /// those are options
      ///
      ///
      /// header
      ///
      ///
      /// footer
      #[bpaf(options, header(h), footer(f))]
  };
  ensure_empty_options(&attributes, &quote!(.descr("those are options").header(h).footer(f)))
}

#[test]
fn header_needs_options() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(header(h))]
      struct Opt {}
  };
  ensure_rejected(
    declaration.expand_parser(),
    "You need to add `options` annotation at the beginning to use this one",
  )
}

#[test]
fn options_with_custom_usage() -> ExpansionCheck {
  ensure_empty_options(&quote!(#[bpaf(options, usage("App: usage"))]), &quote!(.usage("App: usage")))
}

#[test]
fn struct_options2() -> ExpansionCheck {
  let attributes = quote! {
      #[bpaf(options)]
      /// those are options
  };
  ensure_empty_options(&attributes, &quote!(.descr("those are options")))
}

#[test]
fn options_must_come_first() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(private, options)]
      struct Opt {}
  };
  ensure_rejected(
    declaration.expand_parser(),
    "This annotation must be first and used only once: try `#[bpaf(options, ...`",
  )
}

#[test]
fn command_must_come_first() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(private, command)]
      struct Opt {}
  };
  ensure_rejected(
    declaration.expand_parser(),
    "This annotation must be first: try `#[bpaf(command, ...`",
  )
}

#[test]
fn struct_command_no_decor() -> ExpansionCheck {
  let attributes = quote! {
      /// those are options
      #[bpaf(command)]
  };
  ensure_unit_command(&attributes, &quote!(.descr("those are options").command("opt")))
}

#[test]
fn struct_command_decor() -> ExpansionCheck {
  let attributes = quote! {
      /// those are options
      #[bpaf(command, descr(descr), header(header), footer(footer), help(help))]
  };
  let calls = quote!(.descr(descr).header(header).footer(footer).command("opt").help(help));
  ensure_unit_command(&attributes, &calls)
}

#[test]
fn struct_command_short() -> ExpansionCheck {
  let declaration = quote! {
      /// those are options
      #[bpaf(command, short('x'))]
      struct O{ }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn o() -> impl ::bpaf::Parser<O> {
          use ::bpaf::Parser;
          ::bpaf::pure(O{ })
              .to_options()
              .descr("those are options")
              .command("o")
              .short('x')

      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn alias_needs_command() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, short('x'))]
      struct Opt;
  };
  ensure_rejected(
    declaration.expand_parser(),
    "You need to add `command` annotation at the beginning to use this one",
  )
}

#[test]
fn group_help_needs_a_plain_parser() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, group_help("help"))]
      struct Opt;
  };
  ensure_rejected(
    declaration.expand_parser(),
    "This annotation can't be used with either `options` or `command`",
  )
}

#[test]
fn unnamed_command_enum() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(command)]
      enum Opts {
          #[bpaf(command("alpha1"))]
          Alpha,
          Beta,
          Gamma,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opts() -> impl ::bpaf::Parser<Opts> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::pure(Opts::Alpha).to_options().command("alpha1");
              let alt1 = ::bpaf::long("beta").req_flag(Opts::Beta);
              let alt2 = ::bpaf::long("gamma").req_flag(Opts::Gamma);
              ::bpaf::construct!([alt0, alt1, alt2,])
          }
          .to_options()
          .command("opts")
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn enum_markdownish() -> ExpansionCheck {
  let declaration = quote! {
      enum Opt {
          /// Make a tree
          ///
          ///
          ///
          ///
          /// Examples:
          ///
          /// ```sh
          /// cargo 1
          /// cargo 2
          /// ```
          #[bpaf(command, header("x"))]
          Opt { field: bool },
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> impl ::bpaf::Parser<Opt> {
          use ::bpaf::Parser;
          {
              let field = ::bpaf::long("field").switch();
              ::bpaf::construct!(Opt::Opt { field ,})
          }
          .to_options()
          .footer("Examples:\n\n```sh\ncargo 1\ncargo 2\n```")
          .descr("Make a tree")
          .header("x")
          .command("opt")
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn enum_command() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, header(h), footer(f))]
      enum Opt {
          #[bpaf(command("foo"))]
          /// foo doc
          ///
          ///
          /// header
          ///
          ///
          /// footer
          Foo { field: usize },
          /// bar doc
          #[bpaf(command, adjacent)]
          Bar { field: bool }
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> ::bpaf::OptionParser<Opt> {
          use ::bpaf::Parser;
          {
              let alt0 = {
                  let field = ::bpaf::long("field").argument::<usize>("ARG");
                  ::bpaf::construct!(Opt::Foo { field, })
              }
              .to_options()
              .footer("footer")
              .header("header")
              .descr("foo doc")
              .command("foo");

              let alt1 = {
                  let field = ::bpaf::long("field").switch();
                  ::bpaf::construct!(Opt::Bar { field, })
              }
              .to_options()
              .descr("bar doc")
              .command("bar")
              .adjacent();
              ::bpaf::construct!([alt0, alt1, ])
          }
          .to_options()
          .header(h)
          .footer(f)
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn unnamed_struct() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options)]
      struct Opt(
          /// help
          PathBuf
      );
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> ::bpaf::OptionParser<Opt> {
          use ::bpaf::Parser;
          {
              let f0 = ::bpaf::positional::<PathBuf>("ARG").help("help");
              ::bpaf::construct!(Opt(f0,))
          }
          .to_options()
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn unnamed_enum() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, version)]
      enum Opt1 {
          Con1(PathBuf, usize)
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt1() -> ::bpaf::OptionParser<Opt1> {
          use ::bpaf::Parser;
          {
              let f0 = ::bpaf::positional::<PathBuf>("ARG");
              let f1 = ::bpaf::positional::<usize>("ARG");
              ::bpaf::construct!(Opt1::Con1(f0, f1,))
          }
          .to_options()
          .version(env!("CARGO_PKG_VERSION"))
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn enum_to_flag_and_switches() -> ExpansionCheck {
  let declaration = quote! {
      pub enum Opt {
          #[bpaf(long("Foo"), long("fo"))]
          Foo,
          #[bpaf(short)]
          Pff,
          BarFoo,
          Baz(#[bpaf(argument, long("bazz"))] String),
          Strange { strange: String },
          #[bpaf(command("alpha"), usage("custom"))]
          Alpha,
          #[bpaf(command)]
          Omega,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      pub fn opt() -> impl ::bpaf::Parser<Opt> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::long("Foo").long("fo").req_flag(Opt::Foo);
              let alt1 = ::bpaf::short('p').req_flag(Opt::Pff);
              let alt2 = ::bpaf::long("bar-foo").req_flag(Opt::BarFoo);
              let alt3 = {
                  let f0 = ::bpaf::long("bazz").argument::<String>("ARG");
                  ::bpaf::construct!(Opt::Baz(f0, ))
              };
              let alt4 = {
                  let strange = ::bpaf::long("strange").argument::<String>("ARG");
                  ::bpaf::construct!(Opt::Strange { strange, })
              };
              let alt5 = ::bpaf::pure(Opt::Alpha).to_options().usage("custom").command("alpha");
              let alt6 = ::bpaf::pure(Opt::Omega).to_options().command("omega");
              ::bpaf::construct!([alt0, alt1, alt2, alt3, alt4, alt5, alt6, ])
          }
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn unknown_variant_annotation_is_rejected() -> ExpansionCheck {
  let declaration = quote! {
      enum Opt {
          #[bpaf(zzz)]
          Foo,
      }
  };
  ensure_rejected(declaration.expand_parser(), "Unexpected attribute for enum variant annotation")
}

#[test]
fn help_generation() -> ExpansionCheck {
  let declaration = quote! {
      /// descr
      ///   a
      ///
      ///
      ///
      ///
      /// footer
      ///  a
      #[bpaf(options)]
      struct Opt(PathBuf);
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opt() -> ::bpaf::OptionParser<Opt> {
          use ::bpaf::Parser;
          {
              let f0 = ::bpaf::positional::<PathBuf>("ARG");
              ::bpaf::construct!(Opt(f0, ))
          }
          .to_options()
          .descr("descr\n  a")
          .footer("footer\n a")
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn version_with_commands() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, version)]
      enum Action {
          Alpha,
          Beta,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn action() -> ::bpaf::OptionParser<Action> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::long("alpha").req_flag(Action::Alpha);
              let alt1 = ::bpaf::long("beta").req_flag(Action::Beta);
              ::bpaf::construct!([alt0, alt1, ])
          }
          .to_options()
          .version(env!("CARGO_PKG_VERSION"))
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn explicit_version() -> ExpansionCheck {
  let attributes = quote!(#[bpaf(options, version("1.2.3"))]);
  let calls = quote!(.to_options().version("1.2.3"));
  ensure_unit_flag(&attributes, &quote!(fn foo() -> ::bpaf::OptionParser<Foo>), &trait_import(), &calls)
}

#[test]
fn hidden_command() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options)]
      enum Action {
          #[bpaf(command)]
          /// visible help
          Visible,
          /// hidden help
          #[bpaf(command, hide)]
          Hidden,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn action() -> ::bpaf::OptionParser<Action> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::pure(Action::Visible)
                  .to_options()
                  .descr("visible help")
                  .command("visible");

              let alt1 = ::bpaf::pure(Action::Hidden)
                  .to_options()
                  .descr("hidden help")
                  .command("hidden")
                  .hide();

              ::bpaf::construct!([alt0, alt1, ])
          }
          .to_options()
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn req_flag_struct() -> ExpansionCheck {
  let nothing = TokenStream::new();
  ensure_unit_flag(&nothing, &quote!(fn foo() -> impl ::bpaf::Parser<Foo>), &nothing, &nothing)
}

#[test]
fn generate_parser() -> ExpansionCheck {
  let attributes = quote!(#[bpaf(generate(oof))]);
  let nothing = TokenStream::new();
  ensure_unit_flag(&attributes, &quote!(fn oof() -> impl ::bpaf::Parser<Foo>), &nothing, &nothing)
}

#[test]
fn generate_options() -> ExpansionCheck {
  let attributes = quote!(#[bpaf(options, generate(oof))]);
  let calls = quote!(.to_options());
  ensure_unit_flag(&attributes, &quote!(fn oof() -> ::bpaf::OptionParser<Foo>), &trait_import(), &calls)
}

#[test]
fn generate_command() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(command, generate(oof))]
      struct Foo;
  };
  let signature = quote!(fn oof() -> impl ::bpaf::Parser<Foo>);
  ensure_fieldless(declaration, &signature, &quote!(Foo), &quote!(.command("foo")))
}

#[test]
fn command_with_aliases_struct() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(command, short('c'), long("long"), long("long2"))]
      /// help
      struct Command {
          i: bool,
      }
  };
  ensure_aliases(declaration, &quote!(fn command() -> impl ::bpaf::Parser<Command>), &quote!(Command))
}

#[test]
fn command_with_aliases_enum() -> ExpansionCheck {
  let declaration = quote! {
      enum Options {
          #[bpaf(command("command"), short('c'), long("long"), long("long2"))]
          /// help
          Command {
              i: bool,
          }
      }
  };
  ensure_aliases(
    declaration,
    &quote!(fn options() -> impl ::bpaf::Parser<Options>),
    &quote!(Options::Command),
  )
}

#[test]
fn version_with_commands_with_cargo_helper() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options("subcargo"), version)]
      enum Action {
          #[bpaf(command)]
          Alpha,
          #[bpaf(command)]
          Beta,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn action() -> ::bpaf::OptionParser<Action> {
          use ::bpaf::Parser;
          ::bpaf::cargo_helper("subcargo", {
              let alt0 = ::bpaf::pure(Action::Alpha).to_options().command("alpha");
              let alt1 = ::bpaf::pure(Action::Beta).to_options().command("beta");
              ::bpaf::construct!([alt0, alt1, ])
          })
          .to_options()
          .version(env!("CARGO_PKG_VERSION"))
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn named_to_positional_with_metavar() -> ExpansionCheck {
  ensure_positional_field(&quote!(positional("PATH")), "PATH")
}

#[test]
fn named_to_positional_without_metavar() -> ExpansionCheck {
  ensure_positional_field(&quote!(positional), "ARG")
}

#[test]
fn private_visibility() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(private)]
      pub struct Options {
          path: PathBuf,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn options() -> impl ::bpaf::Parser<Options> {
          {
              let path = ::bpaf::long("path").argument::<PathBuf>("ARG");
              ::bpaf::construct!(Options { path, })
          }
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn hidden_default_enum_singleton() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(fallback(Decision::No))]
      enum Decision {
          /// HALP
          #[bpaf(long("YES"))]
          Yes,
          #[bpaf(hide)]
          No,
          #[bpaf(env("x"))]
          Maybe,
          #[bpaf(long("dunno"))]
          Dunno,
          #[bpaf(short('u'))]
          Umm,
          #[bpaf(short('U'))]
          Ummmmmmm,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn decision() -> impl ::bpaf::Parser<Decision> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::long("YES").help("HALP").req_flag(Decision::Yes);
              let alt1 = ::bpaf::long("no").req_flag(Decision::No).hide();
              let alt2 = ::bpaf::env("x").long("maybe").req_flag(Decision::Maybe);
              let alt3 = ::bpaf::long("dunno").req_flag(Decision::Dunno);
              let alt4 = ::bpaf::short('u').req_flag(Decision::Umm);
              let alt5 = ::bpaf::short('U').req_flag(Decision::Ummmmmmm);
              ::bpaf::construct!([alt0, alt1, alt2, alt3, alt4, alt5,])
          }
          .fallback(Decision::No)
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn explicit_external() -> ExpansionCheck {
  ensure_external_field(&quote!(external(actions)), &quote!(actions))
}

#[test]
fn implicit_external() -> ExpansionCheck {
  ensure_external_field(&quote!(external), &quote!(action))
}

#[test]
fn fallback_for_options() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, fallback(Opts::Dummy))]
      enum Opts {
          Llvm,
          Att,
          Dummy,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opts() -> ::bpaf::OptionParser<Opts> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::long("llvm").req_flag(Opts::Llvm);
              let alt1 = ::bpaf::long("att").req_flag(Opts::Att);
              let alt2 = ::bpaf::long("dummy").req_flag(Opts::Dummy);
              ::bpaf::construct!([alt0, alt1, alt2,])
          }
          .fallback(Opts::Dummy)
          .to_options()
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn implicitly_named_switch() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(options, fallback(Opts::Dummy),)]
      struct Opts (#[bpaf(long("release"), switch,)] bool);
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opts() -> ::bpaf::OptionParser<Opts> {
          use ::bpaf::Parser;
          {
              let f0 = ::bpaf::long("release").switch();
              ::bpaf::construct!(Opts(f0,))
          }
          .fallback(Opts::Dummy)
          .to_options()
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn fallback_for_enum() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(fallback(Decision::No),)]
      enum Decision {
          Yes,
          #[bpaf(short, long("nay"),)]
          No,
          #[bpaf(skip,)]
          Undecided,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn decision() -> impl ::bpaf::Parser<Decision> {
          use ::bpaf::Parser;
          {
              let alt0 = ::bpaf::long("yes").req_flag(Decision::Yes);
              let alt1 = ::bpaf::short('n').long("nay").req_flag(Decision::No);
              ::bpaf::construct!([alt0, alt1,])
          }
          .fallback(Decision::No)
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn fallback_for_struct() -> ExpansionCheck {
  let declaration = quote! {
      #[bpaf(fallback(Value { count: 10 }))]
      struct Value {
          count: usize,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn value() -> impl ::bpaf::Parser<Value> {
          use ::bpaf::Parser;
          {
              let count = ::bpaf::long("count").argument::<usize>("ARG");
              ::bpaf::construct!(Value { count, })
          }
          .fallback(Value { count: 10 })
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn adjacent_for_struct() -> ExpansionCheck {
  ensure_two_arguments(&quote!(#[bpaf(adjacent)]), &TokenStream::new(), &quote!(.adjacent()))
}

#[test]
fn adjacent_with_group_help() -> ExpansionCheck {
  let attributes = quote! {
      #[bpaf(adjacent)]
      /// help text
  };
  ensure_two_arguments(&attributes, &trait_import(), &quote!(.adjacent().group_help("help text")))
}

#[test]
fn box_for_struct() -> ExpansionCheck {
  ensure_two_arguments(&quote!(#[bpaf(boxed)]), &trait_import(), &quote!(.boxed()))
}

#[test]
fn no_fields_declaration() -> ExpansionCheck {
  let declaration = quote! {
      struct Opts {}
  };
  let expected = quote! {
      #[doc(hidden)]
      fn opts() -> impl ::bpaf::Parser<Opts> {
          ::bpaf::pure(Opts {})
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn single_unit_command() -> ExpansionCheck {
  ensure_unit_command(&quote!(#[bpaf(command)]), &quote!(.command("opt")))
}

#[test]
fn single_unit_adjacent_command() -> ExpansionCheck {
  ensure_unit_command(&quote!(#[bpaf(command, adjacent,)]), &quote!(.command("opt").adjacent()))
}

#[test]
fn ingore_doc_comment_top_level_1() -> ExpansionCheck {
  let attributes = quote! {
      /// present
      #[bpaf(ignore_rustdoc)]
  };
  let nothing = TokenStream::new();
  ensure_documented_enum(&attributes, &quote!(impl ::bpaf::Parser<Mode>), &nothing, &nothing)
}

#[test]
fn ingore_doc_comment_top_level_2() -> ExpansionCheck {
  let attributes = quote! {
      #[bpaf(options, ignore_rustdoc)]
      /// present
  };
  let output = quote!(::bpaf::OptionParser<Mode>);
  ensure_documented_enum(&attributes, &output, &trait_import(), &quote!(.to_options()))
}

#[test]
fn top_comment_is_group_help_enum() -> ExpansionCheck {
  let docs = quote!(#[doc = " present"]);
  let output = quote!(impl ::bpaf::Parser<Mode>);
  ensure_documented_enum(&docs, &output, &trait_import(), &quote!(.group_help("present")))
}

#[test]
fn top_comment_is_group_help_struct() -> ExpansionCheck {
  let declaration = quote! {
      #[derive(Debug, Clone, Bpaf)]
      /// present
      struct Mode {
          /// help
          intel: bool,
          /// help
          att: bool,
      }
  };
  let expected = quote! {
      #[doc(hidden)]
      fn mode() -> impl ::bpaf::Parser<Mode> {
          use ::bpaf::Parser;
          {
              let intel = ::bpaf::long("intel").help("help").switch();
              let att = ::bpaf::long("att").help("help").switch();
              ::bpaf::construct!(Mode { intel, att, })
          }
          .group_help("present")
      }
  };
  ensure_generates(declaration.expand_parser(), &expected)
}

#[test]
fn max_width() -> ExpansionCheck {
  ensure_switch_options(
    &quote!(options, max_width(110)),
    |fields| quote!(#fields.to_options().max_width(110)),
  )
}

#[test]
fn custom_bpaf_path_options() -> ExpansionCheck {
  let output = quote!(::indirector::bpaf::OptionParser<Items>);
  let import = quote! { use ::indirector::bpaf::Parser; };
  ensure_custom_path(&quote!(options,), &output, &import, &quote!(.to_options()))
}

#[test]
fn custom_bpaf_path_parser() -> ExpansionCheck {
  let nothing = TokenStream::new();
  ensure_custom_path(&nothing, &quote!(impl ::indirector::bpaf::Parser<Items>), &nothing, &nothing)
}
