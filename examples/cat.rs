//! You can open files as part of parsing process too, might not be the best idea though
//! because depending on a context `bpaf` might need to evaluate some parsers multiple times.
//!
//! Main motivation for this example is that you can open a file as part of the argument parsing
//! and give a reader directly to user. In practice to replicate `cat`'s behavior you'd accept
//! multiple files with `many` and open them one by one in your code.

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::io::Read;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::positional;

fn main() -> ExitCode {
  positional::<OsString>("FILE")
    .help("File name to concatenate, with no FILE or when FILE is -, read standard input")
    .optional()
    .parse::<_, Box<dyn Read>, io::Error>(|path| match path {
      Some(name) if name != "-" => Ok(Box::new(File::open(name)?)),
      Some(_) | None => Ok(Box::new(io::stdin())),
    })
    .to_options()
    .descr("Concatenate a file to standard output")
    .run_with(|mut reader| io::copy(&mut reader, &mut io::stdout()).map(drop))
}
