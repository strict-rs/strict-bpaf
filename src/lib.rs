//! Lightweight and flexible command line argument parser with derive and combinatoric style API

//! # Quick links
//! - [Introduction](_documentation::_0_intro) - features, design goals, restrictions
//! - [Tutorials](_documentation::_1_tutorials) - practical learning oriented information and
//!   examples to get you started
//!   + [Types of arguments](_documentation::_1_tutorials::_0_types_of_arguments) - common types of
//!     line options and conventions (optional)
//!   + [Combinatoric API](_documentation::_1_tutorials::_1_combinatoric_api)  - Parse arguments
//!     without using proc macros
//!   + [Derive API](_documentation::_1_tutorials::_2_derive_api) - Create a parser by defining a
//!     structure
//! - [How-to and guides](_documentation::_2_howto) - assumes familiarity with the basics and
//!   explains how to concrete tasks
//! - [Explanations](_documentation::_4_explanation) - theoretical information about abstractions
//!   used by the library, oriented for understanding
//! - [Upstream discussions](https://github.com/pacak/bpaf/discussions) - questions from library
//!   users

//! # A quick start
//!
//! Configure `cargo-strict` and enable `derive` to use the matching `Bpaf` macro.
//!
//! ```text
//! cargo add bpaf@0.10.2 --registry cargo-strict --features derive,dull-color
//! ```
//!
//! Both examples accept the same message and return the parser's exit code.
#![cfg_attr(not(doctest), doc = include_str!("docs2/intro.md"))]

//! ## Consuming items - making `Parser`
//!
//! `bpaf` allows you to describe the parsers using a mix of two APIs: combinatoric and derive.
//! Both APIs can achieve the same results, you can use one that better suits your needs. You can
//! find documentation with more examples following those links.
//!
//! - For an argument with a name you start a [`Cx<Named>`](Cx) builder from a combination of
//!   [`short`], [`long`] and [`env`](crate::env()). At the same time you can attach [`help`](Cx).
//! - [`switch`](Cx::switch) - simple switch that returns `true` if it's present on a command line
//!   and `false` otherwise.
//! - [`flag`](Cx::flag) - a variant of `switch` that lets you return one of two custom values, for
//!   example `Color::On` and `Color::Off`.
//! - [`req_flag`](Cx::req_flag) - a variant of `switch` that only succeeds when its name is present
//!   on a command line
//! - [`argument`](Cx::argument) - named argument containing a value, you can further customize it
//!   with [`adjacent`](Cx)
//! - [`positional`] - positional argument, you can further customize it with [`strict`](Cx::strict)
//! - [`OptionParser::command`] - subcommand parser.
//! - [`any`] and its specialized version [`literal`] are escape hatches that can parse anything not
//!   fitting into usual classification.
//! - [`pure`] and [`pure_with`] - a way to generate a value that can be composed without parsing it
//!   from the command line.
//!
//! ## Transforming and changing parsers
//!
//! By default primitive parsers gives you back a single `bool`, a single `PathBuf` or a single
//! value produced by [`FromStr`](std::str::FromStr) trait, etc. You can further transform it by chaining methods from
//! [`Parser`] trait, some of those methods are applied automagically if you are using derive API.
//!
//! For a numeric argument, a fallback supplies a value when the option is absent. A failed
//! conversion still produces an error. Use `optional().catch()` to restore that input for another
//! parser. An option missing its required argument still produces an error.
//!
//! - [`fallback`](Parser::fallback) and [`fallback_with`](Parser::fallback_with) - return a
//!   different value if parser fails to find what it is looking for. Generated help for former can
//!   be updated to include default value using [`display_fallback`](Cx), [`debug_fallback`](Cx), or
//!   [`format_fallback`](Cx).
//! - [`optional`](Parser::optional) - return `None` if value is missing instead of failing, see
//!   also [`catch`](Cx).
//! - [`many`](Parser::many), [`some`](Parser::some) and [`collect`](Parser::collect) - collect
//!   multiple values into a collection, usually a vector; bound the count with
//!   [`take`](Parser::take), [`at_least`](Parser::at_least) or [`in_range`](Parser::in_range), and
//!   recover from a partially consumed invalid value with [`catch`](Cx).
//! - [`map`](Parser::map), [`parse`](Parser::parse) and [`guard`](Parser::guard) - transform and/or
//!   validate value produced by a parser
//! - [`to_options`](Parser::to_options) - finalize the parser and prepare to run it
//!
//! ## Combining multiple parsers together
//!
//! Once you have parsers for all the primitive fields figured out you can start combining them
//! together to produce a parser for a final result - data type you designed in the step one.
//! For derive API you apply annotations to data types with `#[derive(Bpaf)]` and `#[bpaf(..)]`,
//! with combinatoric API you use [`construct!`](crate::construct!) macro.
//!
//! All fields in a struct needs to be successfully parsed in order for the parser to succeed
//! and only one variant from enum will consume its values at a time.
//!
//! You can use the [`adjacent`](Cx) annotation to parse multiple flags as an adjacent group allowing for
//! more unusual scenarios such as multiple value arguments or chained commands, or [`start_adjacent`](Cx::start_adjacent)
//! for a left-anchored group that must begin at the current position with nothing unparsed to its
//! left.
//!
//! ## Improving user experience
//!
//! `bpaf` would use doc comments on fields and structures in derive mode and and values passed in
//! various `help` methods to generate `--help` documentation, you can further improve it using
//! those methods:
//!
//! - [`hide_usage`](Parser::hide_usage) and [`hide`](Parser::hide) - hide the parser from generated
//!   *Usage* line or whole generated help
//! - [`group_help`](Parser::group_help) and [`with_group_help`](Parser::with_group_help) - add a
//!   common description shared by several parsers
//! - [`custom_usage`](Parser::custom_usage) - customize usage for a primitive or composite parser
//! - [`usage`](OptionParser::usage) and [`with_usage`](OptionParser::with_usage) lets you to
//!   customize whole usage line as a whole either by completely overriding it or by building around
//!   it.
//!
//! By default with completion enabled `bpaf` would complete names for flags, arguments and
//! commands. You can also generate completion for argument values, possible positionals, etc.
//! This requires enabling **autocomplete** cargo feature.
//!
//! - [`complete`](Parser::complete) and [`complete_shell`](Parser::complete_shell)
//!
//! And finally you can generate documentation for command line in markdown, html and manpage
//! formats using [`render_markdown`](OptionParser::render_markdown), [`render_html`](OptionParser::render_html) and [`render_manpage`](OptionParser::render_manpage), for more detailed info see
//! [`doc`] module
//!
//! ## Testing your parsers and running them
//! - [`OptionParser::run_with`] runs the parser on the arguments passed on the command line, then
//!   your program with the parsed value, and gives you the exit code to return from `main`
//! - [`OptionParser::run`] returns the parsed value or a [`RunFailure`] with the parse outcome and
//!   the result of writing the message. [`RunFailure::exit_code`] reports failure for a parse error
//!   or a failed write, including a failed attempt to print help.
//! - [`check_invariants`](OptionParser::check_invariants) checks for a few invariants in the parser
//!   `bpaf` relies on
//! - [`run_inner`](OptionParser::run_inner) runs the parser with custom [`Args`] you can create
//!   either explicitly or implicitly using one of the [`From`] implementations, `Args` can be
//!   customized with [`set_comp`](Args::set_comp) and [`set_name`](Args::set_name).
//! - [`ParseFailure`] contains the parse outcome, you can consume it either by hands or using one
//!   of [`exit_code`](ParseFailure::exit_code), [`into_stdout`](ParseFailure::into_stdout) and
//!   [`into_stderr`](ParseFailure::into_stderr)
//!
//! ## Cargo features
//!
//! The following features are opt-in.
//!
//! - `derive` selects the matching `bpaf_derive` and reexports the `Bpaf` macro.
//! - `batteries` provides helpers built with the public parser API.
//! - `autocomplete` enables shell completion for names and values.
//! - `docgen` generates documentation from help. See [`OptionParser::render_markdown`] and [`doc`].
//! - `extradocs` adds the tutorials, guides, and examples to local Rustdoc.
//! - `bright-color` and `dull-color` add optional dependencies for terminal styling. If both are
//!   enabled, `dull-color` takes precedence.
//!
//! To let users choose a palette at build time, forward these features in your application.
//!
//! ```toml
//! [features]
//! bright-color = ["bpaf/bright-color"]
//! dull-color = ["bpaf/dull-color"]
//! ```

/// Compose several parsers to produce a single result
///
/// # Usage reference
/// ```rust
/// # use bpaf::*;
/// # { struct Res(bool, bool, bool);
/// # let a = short('a').switch(); let b = short('b').switch(); let c = short('c').switch();
/// // structs with unnamed fields:
/// construct!(Res(a, b, c));
/// # }
///
/// # { struct Res { a: bool, b: bool, c: bool }
/// # let a = short('a').switch(); let b = short('b').switch(); let c = short('c').switch();
/// // structs with named fields:
/// construct!(Res {
///   a,
///   b,
///   c
/// });
/// # }
///
/// # { enum Ty { Res(bool, bool, bool) }
/// # let a = short('a').switch(); let b = short('b').switch(); let c = short('c').switch();
/// // enums with unnamed fields:
/// construct!(Ty::Res(a, b, c));
/// # }
///
/// # { enum Ty { Res { a: bool, b: bool, c: bool } }
/// # let a = short('a').switch(); let b = short('b').switch(); let c = short('c').switch();
/// // enums with named fields:
/// construct!(Ty::Res {
///   a,
///   b,
///   c
/// });
/// # }
///
/// # { let a = short('a').switch(); let b = short('b').switch(); let c = short('c').switch();
/// // tuples:
/// construct!(a, b, c);
/// # }
///
/// # { let a = short('a').switch(); let b = short('b').switch(); let c = short('c').switch();
/// // parallel composition, tries all parsers, picks one that consumes the left most value,
/// // or if they consume the same (or not at all) - the left most in a list
/// construct!([a, b, c]);
/// # }
///
/// // defining primitive parsers inside construct macro :)
/// construct!(
///   a(short('a').switch()),
///   b(long("arg").argument::<usize>("ARG"))
/// );
///
/// # { let a = short('a').switch();
/// // defining a boxed parser
/// construct!(a);
/// # }
/// ```
///
/// # Combinatoric usage
/// `construct!` can compose parsers sequentially or in parallel.
///
/// Sequential composition runs each parser and if all of them succeed you get a parser object of a
/// new type back. Placeholder names for values inside `construct!` macro must correspond to both
/// struct/enum names and parser names present in scope. In examples below `a` corresponds to a
/// function and `b` corresponds to a variable name. Note parens in `a()`, you must to use them to
/// indicate function parsers.
///
/// Inside the parens you can put a whole expression to use instead of having to define them in
/// advance: `a(positional::<String>("POS"))`. Probably a good idea to use this approach only for
/// simple parsers.
///
/// ```rust
/// # use bpaf::*;
/// struct Res (u32, u32);
/// enum Ul { T { a: u32, b: u32 } }
///
/// // You can share parameters across multiple construct invocations
/// // if defined as functions
/// fn a() -> impl Parser<u32> {
///     short('a').argument::<u32>("N")
/// }
///
/// // You can construct structs or enums with unnamed fields
/// fn res() -> impl Parser<Res> {
///     let b = short('b').argument::<u32>("n");
///     construct!(Res ( a(), b ))
/// }
///
/// // You can construct structs or enums with named fields
/// fn ult() -> impl Parser<Ul> {
///     let b = short('b').argument::<u32>("n");
///     construct!(Ul::T { a(), b })
/// }
///
/// // You can also construct simple tuples
/// fn tuple() -> impl Parser<(u32, u32)> {
///     let b = short('b').argument::<u32>("n");
///     construct!(a(), b)
/// }
///
/// // You can create boxed version of parsers so the type matches as long
/// // as return type is the same - can be useful for all sort of dynamic parsers
/// fn boxed() -> Box<dyn Parser<u32>> {
///     let a = short('a').argument::<u32>("n");
///     construct!(a)
/// }
///
/// // In addition to having primitives defined before using them - you can also define
/// // them directly inside construct macro. Probably only a good idea if you have only simple
/// // components
/// struct Options {
///     arg: u32,
///     switch: bool,
/// }
///
/// fn coyoda() -> impl Parser<Options> {
///     construct!(Options {
///         arg(short('a').argument::<u32>("ARG")),
///         switch(short('s').switch())
///     })
/// }
/// ```
///
/// Parallel composition picks one of several available parsers (result types must match) and
/// returns a parser object of the same type. Similar to sequential composition you can use parsers
/// from variables or functions:
///
/// ```rust
/// # use bpaf::*;
/// fn b() -> impl Parser<u32> {
///   short('b').argument::<u32>("NUM")
/// }
///
/// fn a_or_b() -> impl Parser<u32> {
///   let a = short('a').argument::<u32>("NUM");
///   construct!([a, b()])
/// }
/// ```
///
/// # Derive usage
///
/// `bpaf` would combine fields of struct or enum constructors sequentially and enum variants in
/// parallel.
/// ```rust
/// # use bpaf::*;
/// // to satisfy this parser user needs to pass both -a and -b
/// #[derive(Debug, Clone, Bpaf)]
/// struct Res {
///   a: u32,
///   b: u32,
/// }
///
/// // to satisfy this parser user needs to pass one (and only one) of -a, -b, -c or -d
/// #[derive(Debug, Clone, Bpaf)]
/// enum Enumeraton {
///   A { a: u32 },
///   B { b: u32 },
///   C { c: u32 },
///   D { d: u32 },
/// }
///
/// // here user needs to pass either both -a AND -b or both -c AND -d
/// #[derive(Debug, Clone, Bpaf)]
/// enum Ult {
///   AB { a: u32, b: u32 },
///   CD { c: u32, d: u32 },
/// }
/// ```
#[macro_export]
macro_rules! construct {
    // construct!(Enum::Cons { a, b, c })
    ($(::)? $ns:ident $(:: $con:ident)* { $($tokens:tt)* }) => {{ $crate::construct!(@prepare [named [$ns $(:: $con)*]] [] $($tokens)*) }};

    // construct!(Enum::Cons ( a, b, c ))
    ($(::)? $ns:ident $(:: $con:ident)* ( $($tokens:tt)* )) => {{ $crate::construct!(@prepare [pos [$ns $(:: $con)*]] [] $($tokens)*) }};

    // construct!( a, b, c )
    ($first:ident $($tokens:tt)*) => {{ $crate::construct!(@prepare [pos] [] $first $($tokens)*) }};

    // construct![a, b, c]
    ([$first:ident $($tokens:tt)*]) => {{ $crate::construct!(@prepare [alt] [] $first $($tokens)*) }};

    (@prepare $ty:tt [$($fields:tt)*] $field:ident () $(, $($rest:tt)*)? ) => {{
        let $field = $field();
        $crate::construct!(@prepare $ty [$($fields)* $field] $($($rest)*)?)
    }};
    (@prepare $ty:tt [$($fields:tt)*] $field:ident ($expr:expr) $(, $($rest:tt)*)?) => {{
        let $field = $expr;
        $crate::construct!(@prepare $ty [$($fields)* $field] $($($rest)*)?)
    }};
    (@prepare $ty:tt [$($fields:tt)*] $field:ident $(, $($rest:tt)*)? ) => {{
        $crate::construct!(@prepare $ty [$($fields)* $field] $($($rest)* )?)
    }};

    (@prepare [alt] [$first:ident $($fields:ident)*]) => {
        $crate::construct!(@alt [$first] $($fields)*)
    };

    (@alt [$this:expr]) => { $this };
    (@alt [$this:expr] $that:ident $($fields:ident)*) => {
        $crate::construct!(@alt [$crate::alternative($this, $that)] $($fields)*)
    };

    (@prepare $ty:tt [$($fields:tt)*]) => {
        $crate::construct!(@fin $ty [ $($fields)* ])
    };

    (@make [named [$($con:tt)+]] [$($fields:ident)*]) => { $($con)+ { $($fields),* } };
    (@make [pos   [$($con:tt)+]] [$($fields:ident)*]) => { $($con)+ ( $($fields),* ) };
    (@make [pos] [$($fields:ident)*]) => { ( $($fields),* ) };


    (@fin [named [$($con:tt)+]] []) => { $crate::pure($($con)+ { })};
    (@fin [pos   [$($con:tt)+]] []) => { $crate::pure($($con)+ ( ))};

    (@fin [pos] [$field:ident]) => {{
        use $crate::Parser;
        $field.boxed()
    }};

    (@fin $ty:tt [$front:ident $($fields:ident)*]) => {{
        use $crate::Parser;
        let meta = $crate::Meta::And(vec![ $front.meta(), $($fields.meta()),* ]);
        let inner = move |failfast: bool, args: &mut $crate::State| {
            let mut $front = $front.eval(args);
            if failfast {
                $front = Ok($front?);
            }
            $(let $fields = $fields.eval(args);)*
            let $front = $front?;
            $(let $fields = $fields?;)*
            ::std::result::Result::Ok::<_, $crate::Error>
                ($crate::construct!(@make $ty [$front $($fields)*]))
        };
        $crate::Cx::new($crate::Con {
            inner,
            meta,
            failfast: false,
        })
    }};
}

#[cfg(feature = "extradocs")]
#[rustfmt::skip]
pub mod _documentation;
/// Implementation of the parser.
mod engine;

pub mod parsers {
  //! Inner parser-state markers that appear inside [`Cx`](crate::Cx) return types
  //!
  //! In most cases you won't be using those names directly — the canonical handle is always
  //! `Cx<…>` (or an erased `Box<dyn Parser<T>>`). They are listed here so concrete `Cx<…>`
  //! types can be named when needed.
  pub use crate::engine::Adjacent;
  pub use crate::engine::Alt;
  #[cfg(feature = "autocomplete")]
  pub use crate::engine::Complete;
  #[cfg(feature = "autocomplete")]
  pub use crate::engine::CompleteShell;
  pub use crate::engine::Con;
  pub use crate::engine::Count;
  pub use crate::engine::Fail;
  pub use crate::engine::Fallback;
  pub use crate::engine::FallbackWith;
  pub use crate::engine::GroupHelp;
  pub use crate::engine::Guard;
  pub use crate::engine::Hide;
  pub use crate::engine::Last;
  pub use crate::engine::Many;
  pub use crate::engine::Map;
  pub use crate::engine::Optional;
  pub use crate::engine::Parsed;
  pub use crate::engine::ParsedCx;
  pub use crate::engine::Pure;
  pub use crate::engine::PureWith;
  pub use crate::engine::StartAdjacent;
  pub use crate::engine::Usage;
  pub use crate::engine::WithGroupHelp;
  pub use crate::engine::params::Anything;
  pub use crate::engine::params::Argument;
  pub use crate::engine::params::Command;
  pub use crate::engine::params::Flag;
  pub use crate::engine::params::Named;
  pub use crate::engine::params::Positional;
}

#[cfg(feature = "bpaf_derive")]
pub use bpaf_derive::Bpaf;

pub use crate::engine::Args;
#[doc(hidden)]
pub use crate::engine::Boxed;
// used by construct macro, not part of public API
#[doc(hidden)]
pub use crate::engine::Con;
pub use crate::engine::Cx;
pub use crate::engine::Doc;
// used by construct macro, not part of public API
#[doc(hidden)]
pub use crate::engine::Error;
pub use crate::engine::InvariantViolation;
pub use crate::engine::MessageStream;
// used by construct macro, not part of public API
#[doc(hidden)]
pub use crate::engine::Meta;
pub use crate::engine::OptionParser;
pub use crate::engine::ParseFailure;
pub use crate::engine::Parser;
#[cfg(feature = "autocomplete")]
pub use crate::engine::RawShellComp;
pub use crate::engine::RenderedParseFailure;
pub use crate::engine::RunFailure;
#[cfg(feature = "autocomplete")]
pub use crate::engine::ShellComp;
// used by construct macro, not part of public API
#[doc(hidden)]
pub use crate::engine::State;
// used by construct macro, not part of public API
#[doc(hidden)]
pub use crate::engine::alternative;
pub use crate::engine::any;
pub use crate::engine::appname;
#[cfg(feature = "batteries")]
pub use crate::engine::batteries;
// used by derive macro, public version is in batteries
#[doc(hidden)]
pub use crate::engine::cargo_helper;
pub use crate::engine::choice;
pub use crate::engine::choice_with;
pub use crate::engine::cx;
pub use crate::engine::doc;
pub use crate::engine::env;
pub use crate::engine::fail;
pub use crate::engine::literal;
pub use crate::engine::long;
pub use crate::engine::params;
pub use crate::engine::positional;
pub use crate::engine::pure;
pub use crate::engine::pure_with;
pub use crate::engine::short;
