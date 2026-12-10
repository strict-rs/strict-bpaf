//
use std::fmt::Display;
use std::str::FromStr;

//
use bpaf::Doc;
use bpaf::Parser;
use bpaf::any;
use bpaf::doc::Style;

/// Parses a string that starts with `name`, returns the suffix parsed in a usual way
pub(super) fn tag<T>(name: &'static str, meta: &str, help: impl Into<Doc>) -> impl Parser<T>
where
  T: FromStr,
  <T as FromStr>::Err: Display,
{
  // closure inside checks if command line argument starts with a given name
  // and if it is - it accepts it, otherwise it behaves like it never saw it
  // it is possible to parse OsString here and strip the prefix with
  // `os_str_bytes` or a similar crate
  any("", move |word: String| Some(word.strip_prefix(name)?.to_owned()))
    // this defines custom metavar for the help message
    // so it looks like something it designed to parse
    .metavar(&[(name, Style::Literal), (meta, Style::Metavar)][..])
    .help(help)
    // this makes it so tag parser tries to read all (unconsumed by earlier parsers)
    // item on a command line instead of trying and failing on the first one
    .anywhere()
    // At this point parser produces `String` while consumer might expect some other
    // type. [`parse`](Parser::parse) handles that
    .parse(|body| body.parse())
}
