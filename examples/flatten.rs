//! All the flags don't have to live in the same structure, this example uses non derive version.
//! with derive API you would use `external` annotation

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;

/// Everything from the command line
#[derive(Debug, Clone)]
struct Cmdline {
  /// switch verbosity on
  verbose:     bool,
  /// nested structure
  daemon_opts: DaemonOpts,
}

/// Options for the daemon
#[derive(Debug, Clone)]
struct DaemonOpts {
  /// daemon user
  user: String,

  /// daemon group
  group: String,
}

fn main() -> ExitCode {
  let verbose = short('v').help("switch verbosity on").switch();
  let user = short('u').help("daemon user").argument::<String>("USER");
  let group = short('g').help("daemon group").argument::<String>("GROUP");
  let daemon_opts = construct!(DaemonOpts {
    user,
    group
  });
  let cmdline = construct!(Cmdline {
    verbose,
    daemon_opts
  });

  cmdline.to_options().run_with(|opts| {
    let mut stdout = io::stdout().lock();
    if opts.verbose {
      writeln!(stdout, "starting the daemon")?;
    }
    writeln!(stdout, "{}:{}", opts.daemon_opts.user, opts.daemon_opts.group)
  })
}
