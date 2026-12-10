use std::fmt::Display as _;
use std::path::PathBuf;

//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Path to log file
  #[bpaf(
        argument("FILE"),
        guard(|log_file| !log_file.is_dir(), "The log file can't be a directory"),
        fallback_with(|| "logfile.txt".parse()),
        format_fallback(|path, f| path.display().fmt(f)),
    )]
  log_file: PathBuf,
}
