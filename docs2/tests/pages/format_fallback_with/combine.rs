use std::fmt::Display as _;
use std::path::PathBuf;

//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  log_file: PathBuf,
}

pub(super) fn options() -> OptionParser<Options> {
  let log_file = long("log-file")
    .help("Path to log file")
    .argument::<PathBuf>("FILE")
    .guard(|log_file| !log_file.is_dir(), "The log file can't be a directory")
    // suppose this reads a path from somewhere and can fail
    .fallback_with(|| "logfile.txt".parse())
    .format_fallback(|path, f| path.display().fmt(f));
  construct!(Options {
    log_file
  })
  .to_options()
}
