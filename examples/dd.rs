//! This is not a typical bpaf usage,
//! but you should be able to replicate command line used by dd

use std::fmt::Display;
use std::io;
use std::io::Write as _;
use std::process::ExitCode;
use std::str::FromStr;

use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::any;
use bpaf::construct;
use bpaf::doc::Style;
use bpaf::short;

/// Parameters of a copy
#[derive(Debug, Clone)]
struct Options {
  /// Usual switch
  magic:      bool,
  /// Copy from here
  in_file:    String,
  /// Copy to here
  out_file:   String,
  /// Copy this many bytes at once
  block_size: usize,
}

/// Parses a string that starts with `name`, returns the suffix parsed in a usual way
fn tag<T>(name: &'static str, meta: &str, help: &'static str) -> impl Parser<T>
where
  T: FromStr,
  <T as FromStr>::Err: Display,
{
  // it is possible to parse OsString here and strip the prefix with
  // `os_str_bytes` or a similar crate
  any("", move |word: String| Some(word.strip_prefix(name)?.to_owned()))
    // this defines custom metavar for the help message
    .metavar(&[(name, Style::Literal), (meta, Style::Metavar)][..])
    .help(help)
    .anywhere()
    .parse(|body| body.parse())
}

/// Parser for all the parameters
#[allow(
  clippy::single_call_fn,
  reason = "documentation of `any` shows what this parser does with different arguments"
)]
fn options() -> OptionParser<Options> {
  let magic = short('m').long("magic").help("a usual switch still works").switch();
  let in_file = tag::<String>("if=", "FILE", "read from FILE")
    .fallback(String::from("-"))
    .display_fallback();
  let out_file = tag::<String>("of=", "FILE", "write to FILE")
    .fallback(String::from("-"))
    .display_fallback();
  // it is possible to parse notation used by dd itself as well,
  // using usize only for simplicity
  let block_size = tag::<usize>("bs=", "SIZE", "read/write SIZE blocks at once")
    .fallback(512)
    .display_fallback();

  construct!(Options {
    magic,
    in_file,
    out_file,
    block_size
  })
  .to_options()
}

fn main() -> ExitCode {
  options().run_with(|opts| {
    let spell = if opts.magic { "with" } else { "without" };
    writeln!(
      io::stdout(),
      "copy {} to {} in blocks of {}, {spell} magic",
      opts.in_file,
      opts.out_file,
      opts.block_size
    )
  })
}
