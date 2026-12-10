//! Tokens generated for a single field.

use proc_macro2::TokenStream;
use quote::ToTokens as _;
use quote::quote;
use syn::Attribute;
use syn::Result;
use syn::Token;
use syn::Visibility;
use syn::parse::ParseStream;
use syn::parse::Parser as _;

use super::attrs::parse_bpaf_doc_attrs;
use super::expansion::ExpansionCheck;
use super::expansion::ensure_generates;
use super::expansion::ensure_rejected;
use super::lower::lower_field;
use super::parse::RawField;

/// Parse a single field the way it is written inside of a struct.
fn read_field(input: ParseStream<'_>, named: bool) -> Result<RawField> {
  let attrs = input.call(Attribute::parse_outer)?;
  let _visibility: Visibility = input.parse()?;
  let mut name = None;
  if named {
    name = Some(input.parse()?);
    let _colon: Token![:] = input.parse()?;
  }
  let ty = input.parse()?;
  let (annotations, docs) = parse_bpaf_doc_attrs(&attrs)?;
  Ok(RawField {
    name,
    ty,
    annotations,
    docs,
  })
}

/// Generate the parser of a struct field.
fn named(field: TokenStream) -> Result<TokenStream> {
  let raw = (|input: ParseStream<'_>| read_field(input, true)).parse2(field)?;
  Ok(lower_field(raw)?.to_token_stream())
}

/// Generate the parser of a tuple field.
fn unnamed(field: TokenStream) -> Result<TokenStream> {
  let raw = (|input: ParseStream<'_>| read_field(input, false)).parse2(field)?;
  Ok(lower_field(raw)?.to_token_stream())
}

/// Define a test for each case `test_name: kind(field) => outcome`.
///
/// The kind is [`named`] or [`unnamed`]. The outcome is the generated parser in braces, or the
/// diagnostic that rejects the field.
macro_rules! field_tests {
  (@ensure $expansion:expr, { $($expected:tt)* }) => {
    ensure_generates($expansion, &quote!($($expected)*))
  };
  (@ensure $expansion:expr, $diagnostic:literal) => {
    ensure_rejected($expansion, $diagnostic)
  };
  ($($test_name:ident: $kind:ident($($field:tt)*) => $outcome:tt)*) => {
    $(
      #[test]
      fn $test_name() -> ExpansionCheck {
        field_tests!(@ensure $kind(quote!($($field)*)), $outcome)
      }
    )*
  };
}

field_tests! {
  implicit_parser: named(#[doc = " help"] number: usize)
    => { ::bpaf::long("number").help("help").argument::<usize>("ARG") }

  implicit_parser_custom_help: named(#[doc = " help"] #[bpaf(help(custom_help))] number: usize)
    => { ::bpaf::long("number").help(custom_help).argument::<usize>("ARG") }

  short_long: named(#[bpaf(short, long)] number: usize)
    => { ::bpaf::short('n').long("number").argument::<usize>("ARG") }

  derive_fallback: named(#[bpaf(fallback(3.1415))] number: f64)
    => { ::bpaf::long("number").argument::<f64>("ARG").fallback(3.1415) }

  derive_fallback_display: named(#[bpaf(fallback(3.1415), display_fallback)] number: f64)
    => { ::bpaf::long("number").argument::<f64>("ARG").fallback(3.1415).display_fallback() }

  adjacent_argument: named(#[bpaf(argument, adjacent)] number: f64)
    => { ::bpaf::long("number").argument::<f64>("ARG").adjacent() }

  derive_fallback_with: named(#[bpaf(fallback_with(external))] number: f64)
    => { ::bpaf::long("number").argument::<f64>("ARG").fallback_with(external) }

  derive_external_help: named(#[doc = " help"] #[bpaf(external(level))] number: f64)
    => { level() }

  derive_external_no_help: named(#[bpaf(external(level))] number: f64)
    => { level() }

  derive_external_with_path: named(#[bpaf(external(path::level))] number: f64)
    => { path::level() }

  derive_external_nohelp: named(#[doc = " help"] #[bpaf(external(level), fallback(3.1415))] number: f64)
    => { level().fallback(3.1415) }

  derive_field_guard: named(#[bpaf(guard(positive, "msg"))] number: usize)
    => { ::bpaf::long("number").argument::<usize>("ARG").guard(positive, "msg") }

  derive_field_guard_const: named(#[bpaf(guard(positive, MSG))] number: usize)
    => { ::bpaf::long("number").argument::<usize>("ARG").guard(positive, MSG) }

  derive_help: named(
      /// multi
      ///
      /// vis
      ///  hidden
      pub(crate) flag: bool
    )
    => { ::bpaf::long("flag").help("multi\n\nvis\n hidden").switch() }

  map_requires_explicit_parser: named(#[bpaf(argument::<usize>("NUM"), map(double))] number: usize)
    => { ::bpaf::long("number").argument::<usize>("NUM").map(double) }

  map_requires_explicit_parser2: named(#[bpaf(map(double))] pub number: usize)
    => "Can't derive implicit consumer with this annotation present"

  check_guard: unnamed(#[bpaf(guard(odd, "must be odd"))] usize)
    => { ::bpaf::positional::<usize>("ARG").guard(odd, "must be odd") }

  pure_value: unnamed(#[bpaf(pure(42))] #[doc = " Ignored"] usize)
    => { ::bpaf::pure(42) }

  pure_with_value: unnamed(#[bpaf(pure_with(detect_color))] #[doc = " Ignored"] usize)
    => { ::bpaf::pure_with(detect_color) }

  check_fallback: named(#[bpaf(argument("SPEED"), fallback(42.0))] speed: f64)
    => { ::bpaf::long("speed").argument::<f64>("SPEED").fallback(42.0) }

  check_many_files_implicit: named(files: Vec<std::path::PathBuf>)
    => { ::bpaf::long("files").argument::<std::path::PathBuf>("ARG").many() }

  many_catch: named(#[bpaf(argument("FILE"), many, catch)] files: Vec<std::path::PathBuf>)
    => { ::bpaf::long("files").argument::<std::path::PathBuf>("FILE").many().catch() }

  collect_catch: named(#[bpaf(argument("FILE"), collect, catch)] files: Vec<std::path::PathBuf>)
    => { ::bpaf::long("files").argument::<std::path::PathBuf>("FILE").collect().catch() }

  option_catch: named(#[bpaf(argument("FILE"), optional, catch)] files: Option<std::path::PathBuf>)
    => { ::bpaf::long("files").argument::<std::path::PathBuf>("FILE").optional().catch() }

  some_catch: named(#[bpaf(argument("ARG"), some("files"), catch)] files: Vec<std::path::PathBuf>)
    => { ::bpaf::long("files").argument::<std::path::PathBuf>("ARG").some("files").catch() }

  check_option_file_implicit: named(files: Option<PathBuf>)
    => { ::bpaf::long("files").argument::<PathBuf>("ARG").optional() }

  check_guard_fallback: named(#[bpaf(guard(positive, "must be positive"), fallback(1))] num: u32)
    => { ::bpaf::long("num").argument::<u32>("ARG").guard(positive, "must be positive").fallback(1) }

  better_error_for_unnamed_argument: unnamed(#[bpaf(argument("FILE"))] pub PathBuf)
    => "This consumer needs a name, you can specify it with long(\"name\") or short('n')"

  postprocessing_after_external: named(#[bpaf(external(verbose), fallback(42))] verbose: usize)
    => { verbose().fallback(42) }

  optional_external: named(#[bpaf(external(verbose))] verbose: Option<String>)
    => { verbose() }

  optional_external_shortcut: named(#[bpaf(external)] verbose: Option<String>)
    => { verbose() }

  optional_external_unnamed: unnamed(#[bpaf(external(verbose))] Option<String>)
    => { verbose() }

  unnamed_external_needs_a_path: unnamed(#[bpaf(external)] Option<String>)
    => "Can't derive name for this external, try specifying one"

  optional_field_is_sane: named(name: Option<String>)
    => { ::bpaf::long("name").argument::<String>("ARG").optional() }

  vec_field_is_sane: named(names: Vec<String>)
    => { ::bpaf::long("names").argument::<String>("ARG").many() }

  positional_named_fields: named(#[bpaf(positional("ARG"))] name: String)
    => { ::bpaf::positional::<String>("ARG") }

  positional_takes_no_name: named(#[bpaf(positional("ARG"), long)] name: String)
    => "field doesn't take a name annotation"

  strict_positional_named_fields: named(#[bpaf(positional("ARG"), strict)] name: String)
    => { ::bpaf::positional::<String>("ARG").strict() }

  non_strict_positional_named_fields: named(#[bpaf(positional("ARG"), non_strict)] name: String)
    => { ::bpaf::positional::<String>("ARG").non_strict() }

  optional_named_pathed: named(#[bpaf(long, short)] pub config: Option<aws::Location>)
    => { ::bpaf::long("config").short('c').argument::<aws::Location>("ARG").optional() }

  optional_unnamed_pathed: unnamed(#[bpaf(long("config"), short('c'))] Option<aws::Location>)
    => { ::bpaf::long("config").short('c').argument::<aws::Location>("ARG").optional() }

  unnamed_field_needs_an_explicit_short_name: unnamed(#[bpaf(short)] String)
    => "Can't derive an explicit name for unnamed struct, try adding a name here like short('f')"

  unnamed_field_needs_an_explicit_long_name: unnamed(#[bpaf(long)] String)
    => "Can't derive an explicit name for unnamed struct, try adding a name here like long(\"arg\")"

  implicit_optional_argument_with_name: named(#[bpaf(argument("N"))] config: Option<u64>)
    => { ::bpaf::long("config").argument::<u64>("N").optional() }

  explicit_optional_argument_with_name: named(#[bpaf(argument("N"), optional)] config: Option<u64>)
    => { ::bpaf::long("config").argument::<u64>("N").optional() }

  optional_argument_with_name_complete: named(#[bpaf(argument("N"), complete(magic), group("hi"))] config: Option<u64>)
    => { ::bpaf::long("config").argument::<u64>("N").optional().complete(magic).group("hi") }

  optional_argument_with_name_shell_complete: named(#[bpaf(argument("N"), complete_shell(magic))] config: Option<u64>)
    => { ::bpaf::long("config").argument::<u64>("N").optional().complete_shell(magic) }

  some_arguments: named(#[bpaf(argument("N"), some("need params"))] config: Vec<u32>)
    => { ::bpaf::long("config").argument::<u32>("N").some("need params") }

  env_argument: named(#[bpaf(env(sim::DB), argument("N"), some("need params"))] config: Vec<u32>)
    => { ::bpaf::long("config").env(sim::DB).argument::<u32>("N").some("need params") }

  explicit_switch_argument: named(#[bpaf(switch)] item: bool)
    => { ::bpaf::long("item").switch() }

  explicit_req_flag_argument: named(#[bpaf(req_flag(true))] item: bool)
    => { ::bpaf::long("item").req_flag(true) }

  implicit_switch_argument: named(item: bool)
    => { ::bpaf::long("item").switch() }

  explicit_flag_argument_1: named(#[bpaf(flag(true, false))] item: bool)
    => { ::bpaf::long("item").flag(true, false) }

  explicit_flag_argument_2: named(#[bpaf(flag(True, False))] item: Bool)
    => { ::bpaf::long("item").flag(True, False) }

  explicit_flag_argument_3: named(#[bpaf(flag(True, False), optional)] item: Option<Bool>)
    => { ::bpaf::long("item").flag(True, False).optional() }

  hide_and_group_help: named(#[bpaf(hide, group_help("potato"))] item: bool)
    => { ::bpaf::long("item").switch().hide().group_help("potato") }

  any_field_1: named(#[bpaf(any("ARG", Some))] #[doc = " help"] field: OsString)
    => { ::bpaf::any::<OsString, _, _>("ARG", Some).help("help") }

  unnamed_field_with_ignore_rustdoc: unnamed(#[bpaf(any("FOO", Some), ignore_rustdoc)] #[doc = " help"] String)
    => { ::bpaf::any::<String, _, _>("FOO", Some) }

  any_field_2: unnamed(#[bpaf(any("FOO", Some))] #[doc = " help"] String)
    => { ::bpaf::any::<String, _, _>("FOO", Some).help("help") }

  any_field_3: unnamed(#[bpaf(any("FOO", Some))] #[doc = " help"] Vec<String>)
    => { ::bpaf::any::<String, _, _>("FOO", Some).help("help").many() }

  any_field_4: unnamed(#[bpaf(any("FOO", Some))] #[doc = " help"] Vec<OsString>)
    => { ::bpaf::any::<OsString, _, _>("FOO", Some).help("help").many() }

  any_field_custom_help: unnamed(#[bpaf(any("FOO", Some), help(custom_help))] #[doc = " help"] Vec<OsString>)
    => { ::bpaf::any::<OsString, _, _>("FOO", Some).help(custom_help).many() }

  any_field_5: unnamed(#[bpaf(any("FOO", check))] #[doc = " help"] Vec<OsString>)
    => { ::bpaf::any::<OsString, _, _>("FOO", check).help("help").many() }

  any_field_many_custom_help: unnamed(#[bpaf(any("FOO", check), help(custom_help))] #[doc = " help"] Vec<OsString>)
    => { ::bpaf::any::<OsString, _, _>("FOO", check).help(custom_help).many() }

  any_field_6: unnamed(#[bpaf(any("FOO", |x| (x == "--lit").then_some(())))] #[doc = " help"] ())
    => { ::bpaf::any("FOO", |x| (x == "--lit").then_some(())).help("help") }

  unit_fields_are_required: named(#[doc = " help"] name: ())
    => { ::bpaf::long("name").help("help").req_flag(()) }

  ignore_rustdoc_without_help: named(#[doc = " help"] #[bpaf(ignore_rustdoc)] name: ())
    => { ::bpaf::long("name").req_flag(()) }

  ignore_rustdoc_with_help: named(#[doc = " help"] #[bpaf(help("custom help"), ignore_rustdoc)] name: ())
    => { ::bpaf::long("name").help("custom help").req_flag(()) }

  unit_fields_are_required_custom_help: named(#[doc = " help"] #[bpaf(help(custom_help))] name: ())
    => { ::bpaf::long("name").help(custom_help).req_flag(()) }

  second_consumer_is_rejected: named(#[bpaf(switch, argument("N"))] name: String)
    => "Structure annotation can have only one consumer attribute"

  second_help_is_rejected: named(#[bpaf(help("one"), help("two"))] name: String)
    => "Structure annotation can have only one help attribute"

  unknown_annotation_is_rejected: named(#[bpaf(potato)] name: String)
    => "Unexpected attribute in field annotation"

  hide_usage: named(#[bpaf(hide_usage)] field: u32)
    => { ::bpaf::long("field").argument::<u32>("ARG").hide_usage() }

  custom_usage: named(#[bpaf(custom_usage(usage()))] field: u32)
    => { ::bpaf::long("field").argument::<u32>("ARG").custom_usage(usage()) }

  argument_with_manual_parse: named(#[bpaf(argument::<String>("N"), parse(twice_the_num))] number: u32)
    => { ::bpaf::long("number").argument::<String>("N").parse(twice_the_num) }

  optional_external_strange: named(#[bpaf(optional, external(seed),)] number: u32)
    => { seed().optional() }

  fallback_with_lambda: named(
      #[doc = " help"]
      #[bpaf(argument::<String>("FLAGS"), fallback_with(|| Ok::<_, ()>("http-only")),)]
      session_flags: String
    )
    => { ::bpaf::long("session-flags").help("help").argument::<String>("FLAGS").fallback_with(| | Ok::<_,()>("http-only")) }

  positional_bool: named(#[bpaf(positional::<bool>("O_O"))] flag: bool)
    => { ::bpaf::positional::<bool>("O_O") }

  pure_optional_named: named(#[bpaf(pure(x))] flag: Option<Vec<X>>)
    => { ::bpaf::pure(x) }

  pure_vec_named: named(#[bpaf(pure(x))] flag: Vec<X>)
    => { ::bpaf::pure(x) }

  pure_optional_pos: unnamed(#[bpaf(pure(x))] Option<Vec<X>>)
    => { ::bpaf::pure(x) }

  raw_literal: named(r#in: bool)
    => { ::bpaf::long("in").switch() }

  any_anywhere: named(#[bpaf(any::<isize>("LIMIT", isize_to_usize), anywhere)] num: isize)
    => { ::bpaf::any::<isize, _, _>("LIMIT", isize_to_usize).anywhere() }
}
