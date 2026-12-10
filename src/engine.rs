//! Implementation of the parser. The crate root re-exports everything public.

/// A single command line argument.
mod arg;
/// Command line arguments and the state of parsing them.
mod args;
#[cfg(feature = "batteries")]
pub mod batteries;
/// Text with semantic styles and its renderers.
mod buffer;
/// Terminal colors.
mod color;
/// Completion generation.
#[cfg(feature = "autocomplete")]
mod complete_gen;
/// Arguments shells use to talk to the completion mechanism.
#[cfg(feature = "autocomplete")]
mod complete_run;
/// Output formats for different shells.
#[cfg(feature = "autocomplete")]
mod complete_shell;
/// Plain text and terminal renderer.
mod console;
/// Parser builder.
mod cx;
pub mod doc;
/// Unsuccessful parsing outcomes.
mod error;
/// Escaping rules of roff.
#[cfg(feature = "docgen")]
mod escape;
/// Conversion of command line values into user types.
mod from_os_str;
/// Html and markdown renderers.
mod html;
/// Parser with everything needed to run it.
mod info;
/// Primitive items a parser can consume.
mod item;
/// Manual page renderer.
#[cfg(feature = "docgen")]
mod manpage;
/// Structure of a parser.
mod meta;
/// Help message generation.
mod meta_help;
/// Typo suggestions.
mod meta_youmean;
pub mod params;
/// Parser trait and functions that create parsers.
mod parser;
/// Roff document composer.
#[cfg(feature = "docgen")]
mod roff;
/// Text formatting rules shared by every renderer.
mod splitter;
/// Parser combinators.
mod structs;

pub use args::Args;
pub use args::State;
pub use buffer::Doc;
#[cfg(feature = "autocomplete")]
pub use complete_shell::CompleteShell;
#[cfg(feature = "autocomplete")]
pub use complete_shell::RawShellComp;
#[cfg(feature = "autocomplete")]
pub use complete_shell::ShellComp;
pub use cx::Boxed;
pub use cx::Cx;
pub use cx::cx;
pub use error::Error;
pub use error::InvariantViolation;
pub use error::MessageStream;
pub use error::ParseFailure;
pub use error::RenderedParseFailure;
pub use error::RunFailure;
pub use info::OptionParser;
pub use meta::Meta;
pub use parser::Parser;
pub use parser::alternative;
pub use parser::any;
pub use parser::appname;
pub use parser::cargo_helper;
pub use parser::choice;
pub use parser::choice_with;
pub use parser::env;
pub use parser::fail;
pub use parser::literal;
pub use parser::long;
pub use parser::positional;
pub use parser::pure;
pub use parser::pure_with;
pub use parser::short;
pub use structs::Adjacent;
pub use structs::Alt;
#[cfg(feature = "autocomplete")]
pub use structs::Complete;
pub use structs::Con;
pub use structs::Count;
pub use structs::Fail;
pub use structs::Fallback;
pub use structs::FallbackWith;
pub use structs::GroupHelp;
pub use structs::Guard;
pub use structs::Hide;
pub use structs::Last;
pub use structs::Many;
pub use structs::Map;
pub use structs::Optional;
pub use structs::Parsed;
pub use structs::ParsedCx;
pub use structs::Pure;
pub use structs::PureWith;
pub use structs::StartAdjacent;
pub use structs::Usage;
pub use structs::WithGroupHelp;
