//! Cargo frontend with dynamic completion

use std::env;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::io;
use std::io::Write as _;
use std::process::Command;
use std::process::ExitCode;

use bpaf::Args;
use bpaf::ParseFailure;
use bpaf::RunFailure;
use bpaf_cauwugo::CargoArgs as _;
use bpaf_cauwugo::opts::cauwugo_opts;
use bpaf_cauwugo::run::passthrough;

/// Cargo commands and arguments this program can handle
const SUPPORTED: [&str; 9] = ["--help", "--version", "-V", "add", "build", "check", "clean", "run", "test"];

/// Run cargo and exit the same way it does
fn run_cargo(args: Vec<OsString>) -> io::Result<ExitCode> {
  let status = Command::new("cargo").args(args).status()?;
  // there's no code if cargo is stopped by a signal
  let code = status.code().and_then(|code| u8::try_from(code).ok());
  Ok(code.map_or(ExitCode::FAILURE, ExitCode::from))
}

/// Can parser deal with a command line that starts with this?
#[allow(
  clippy::single_call_fn,
  reason = "cargo gets everything this function rejects, including commands from other programs"
)]
fn is_supported(first: &OsStr) -> bool {
  first
    .to_str()
    .is_some_and(|word| SUPPORTED.contains(&word) || word.starts_with("--bpaf"))
}

fn main() -> io::Result<ExitCode> {
  if env::args_os().nth(1).is_some_and(|first| !is_supported(&first)) {
    return run_cargo(env::args_os().skip(1).collect());
  }

  let mut stdout = io::stdout().lock();
  let opts = match cauwugo_opts().run_inner(Args::current_args()) {
    Ok(opts) => opts,
    Err(failure) => {
      if let (&ParseFailure::Completion(_), Some(completion)) = (&failure, passthrough()) {
        stdout.write_all(completion.as_bytes())?;
        return Ok(ExitCode::SUCCESS);
      }
      let stopped = RunFailure {
        written: failure.print_message(100),
        failure,
      };
      return Ok(stopped.exit_code());
    }
  };

  let mut args = Vec::new();
  opts.cauwugo.pass_to(&mut args);

  if opts.bpaf_verbose {
    writeln!(stdout, "cargo {}", args.join(OsStr::new(" ")).display())?;
  }

  if opts.bpaf_dry {
    Ok(ExitCode::SUCCESS)
  } else {
    run_cargo(args)
  }
}
