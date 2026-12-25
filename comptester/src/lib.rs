//! Drives real shells to test `bpaf`'s dynamic completion end to end.
//!
//! Each helper starts a shell in a pseudo-terminal, types a command line that ends with Tab and
//! returns the screen as the user would see it.

use std::env;
use std::env::JoinPathsError;
use std::fs;
use std::fs::File;
use std::hash::DefaultHasher;
use std::hash::Hash as _;
use std::hash::Hasher as _;
use std::io;
use std::io::Read as _;
use std::io::Write as _;
use std::iter;
use std::num::NonZeroU16;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use ptyprocess::PtyProcess;
use ptyprocess::Signal;
use thiserror::Error;
use vt100::Parser;
use vt100::Screen;

/// Screen width used by the shell completion tests.
pub const WIDTH: NonZeroU16 = cells(120);
/// Screen width used to render completion examples in the documentation.
pub const DOC_WIDTH: NonZeroU16 = cells(80);
/// Screen height shared by every emulated terminal.
const HEIGHT: NonZeroU16 = cells(60);
/// Silence after which zsh is done drawing.
const SLOW_SHELL_TIMEOUT: Duration = Duration::from_millis(100);
/// Silence after which bash, fish and elvish are done drawing. They show the typed text first, then
/// run the program being completed and the code it prints before they draw the result.
const LATE_RESULT_TIMEOUT: Duration = Duration::from_millis(400);
/// Upper bound on waiting for a shell's first byte in a phase (startup, or a completion's first
/// output). Generous enough never to race a slow start, but finite so a silent shell can't hang.
const FIRST_BYTE_TIMEOUT: Duration = Duration::from_secs(5);
/// Start of a terminfo capability query.
const XTGETTCAP: &[u8] = b"\x1bP+q";
/// End of a terminal string sequence.
const STRING_TERMINATOR: &[u8] = b"\x1b\\";

/// Why a completion could not be captured.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CompletionError {
  /// Reading the repository or talking to the shell failed.
  #[error(transparent)]
  Io(#[from] io::Error),
  /// The pseudo-terminal could not be created or controlled.
  #[error("can't control the pseudo-terminal")]
  Terminal(#[from] ptyprocess::Error),
  /// The examples directory can't be a part of `PATH`.
  #[error(transparent)]
  SearchPath(#[from] JoinPathsError),
  /// Tests run from a package directory inside the repository.
  #[error("{0} is not inside the repository")]
  OutsideRepository(PathBuf),
  /// The thread that reads the shell's output panicked.
  #[error("the terminal reader panicked")]
  Reader,
}

/// A terminal dimension, at least one cell.
const fn cells(count: u16) -> NonZeroU16 {
  match NonZeroU16::new(count) {
    Some(cells) => cells,
    None => NonZeroU16::MIN,
  }
}

/// The visible screen as plain text, with trailing whitespace trimmed from each line and
/// trailing blank lines removed — matching how the completion snapshots are written.
///
/// A shell draws its completion menu by writing terminal control sequences — cursor motion, scroll
/// regions, line/character edits, full redraws — to the pty rather than the final text. A complete
/// VT102 emulator resolves them to what the user actually sees.
#[allow(
  clippy::single_call_fn,
  reason = "reading the emulated screen back is independent of how a session drives the shell"
)]
fn render(screen: &Screen) -> String {
  let (rows, columns) = screen.size();
  let cell = |row, column| match screen.cell(row, column) {
    Some(cell) if cell.has_contents() => cell.contents(),
    _ => " ",
  };
  let lines = (0..rows.get())
    .map(|row| (0..columns.get()).map(|column| cell(row, column)).collect::<String>())
    .map(|line| line.trim_end().to_owned())
    .collect::<Vec<_>>();
  lines.join("\n").trim_end().to_owned()
}

/// How to end a shell once its screen has settled.
#[derive(Clone, Copy)]
enum Stop {
  /// Ask the shell to exit. bash flushes its completion while exiting, so killing it drops that.
  Exit,
  /// Kill the shell. fish erases its completion pager on any signal it can catch.
  Kill,
}

/// One shell run.
struct Session<'input> {
  /// Shell to start.
  command: Command,
  /// Terminal echo; bash produces nothing without it.
  echo:    bool,
  /// Keys to type.
  input:   &'input str,
  /// Screen width.
  width:   NonZeroU16,
  /// Silence after which the shell is done drawing.
  timeout: Duration,
  /// How to end the shell.
  stop:    Stop,
}

impl Session<'_> {
  /// Type the input and return the screen.
  fn capture(self) -> Result<String, CompletionError> {
    // Loading the completion machinery (sourcing rc files, defining completion functions) takes a
    // while, so the shell needs room to settle both before we drive it and after.
    let mut process = PtyProcess::spawn(self.command)?;
    process.set_window_size(self.width.get(), HEIGHT.get())?;
    let _echo_applied: bool = process.set_echo(self.echo, None)?;

    let mut terminal = Parser::new(HEIGHT, self.width, 0);
    let mut stream = process.get_raw_handle()?;

    // Read the pty on a dedicated thread so the orchestration below can use channel timeouts
    // to detect "the shell went quiet" instead of being stuck in a blocking read.
    let (sender, output) = mpsc::channel();
    let source = stream.try_clone()?;
    let reader = thread::spawn(move || forward_output(source, &sender));

    // Let the shell finish starting and settle at its prompt before sending anything. With echo
    // on, the tty echoes our input the instant it is written; if that lands while the shell is
    // still starting up, the idle detector would trip on the echo and the shell would be killed
    // before it ever reaches a prompt.
    drain_until_idle(&output, &mut terminal, &mut stream, self.timeout)?;
    // Let the editor paint the command line before pressing Tab. Otherwise
    // that redraw can start the idle timer while completion is still running.
    // Keep consecutive Tabs together for shells that list matches on the second.
    let phases: [&str; 2] = self
      .input
      .find('\t')
      .and_then(|at| self.input.split_at_checked(at))
      .unwrap_or((self.input, ""))
      .into();
    for keys in phases {
      if !keys.is_empty() {
        stream.write_all(keys.as_bytes())?;
        stream.flush()?;
        drain_until_idle(&output, &mut terminal, &mut stream, self.timeout)?;
      }
    }

    match self.stop {
      Stop::Kill => process.kill(Signal::SIGKILL)?,
      Stop::Exit => {
        let _exited: bool = process.exit(false)?;
      }
    }
    reader.join().map_err(|_panic| CompletionError::Reader)?;
    Ok(render(terminal.screen()))
  }
}

/// Complete `input` in zsh.
///
/// # Errors
///
/// Returns [`CompletionError`] if zsh can't be started or driven.
pub fn zsh_comptest(input: &str) -> Result<String, CompletionError> {
  zsh_comptest_with(input, WIDTH)
}

/// Complete `input` in zsh on a screen that is `width` cells wide.
///
/// # Errors
///
/// Returns [`CompletionError`] if zsh can't be started or driven.
#[allow(
  clippy::single_call_fn,
  reason = "public entry point for the documentation generator, which renders on a narrower screen"
)]
pub fn zsh_comptest_with(input: &str, width: NonZeroU16) -> Result<String, CompletionError> {
  let repository = repository()?;
  let mut command = shell("zsh", &repository)?;
  let _command: &mut Command = command.env("ZDOTDIR", repository.join("dotfiles/zdotdir"));
  Session {
    command,
    echo: false,
    input,
    width,
    timeout: SLOW_SHELL_TIMEOUT,
    stop: Stop::Exit,
  }
  .capture()
}

/// Complete `input` in bash.
///
/// # Errors
///
/// Returns [`CompletionError`] if bash can't be started or driven.
pub fn bash_comptest(input: &str) -> Result<String, CompletionError> {
  let repository = repository()?;
  let mut command = shell("bash", &repository)?;
  let _command: &mut Command = command
    // Interactive bash sources the host's system-wide rc (e.g. /etc/bash.bashrc) before our
    // --rcfile. On hosts that wire a build-environment profile in there, its `pyenv init`
    // ends in a `pyenv rehash` that intermittently prints an error onto the terminal, corrupting
    // the scraped completion. That profile skips re-initialization when `_BUILDENV_LOADED` is
    // already set, so mark it loaded to keep pyenv out of the screen; the `_filedir` helper
    // bpaf's bash completion needs is sourced independently and stays available.
    .env("_BUILDENV_LOADED", "1")
    .arg("--rcfile")
    .arg(repository.join("dotfiles/.bashrc"));
  Session {
    command,
    echo: !input.contains("\t\t"),
    input,
    width: WIDTH,
    timeout: LATE_RESULT_TIMEOUT,
    stop: Stop::Exit,
  }
  .capture()
}

/// Complete `input` in fish.
///
/// # Errors
///
/// Returns [`CompletionError`] if fish can't be started or driven.
pub fn fish_comptest(input: &str) -> Result<String, CompletionError> {
  xdg_comptest("fish", input, LATE_RESULT_TIMEOUT, Stop::Kill)
}

/// Complete `input` in elvish.
///
/// # Errors
///
/// Returns [`CompletionError`] if elvish can't be started or driven.
pub fn elvish_comptest(input: &str) -> Result<String, CompletionError> {
  xdg_comptest("elvish", input, LATE_RESULT_TIMEOUT, Stop::Exit)
}

/// Complete `input` in a shell that reads its configuration from `XDG_CONFIG_HOME`.
fn xdg_comptest(program: &str, input: &str, timeout: Duration, stop: Stop) -> Result<String, CompletionError> {
  let repository = repository()?;
  let mut command = shell(program, &repository)?;
  // elvish sessions share a background daemon through a socket in the runtime directory. Tests
  // start several of them at once, and one can connect while another shuts the daemon down, so
  // every input gets directories of its own.
  let mut hasher = DefaultHasher::new();
  (program, input).hash(&mut hasher);
  let private = repository.join(format!("target/comptester/{:016x}", hasher.finish()));
  fs::create_dir_all(&private)?;
  let _command: &mut Command = command
    .env("XDG_CONFIG_HOME", repository.join("dotfiles"))
    .env("XDG_RUNTIME_DIR", &private)
    .env("XDG_STATE_HOME", &private);
  Session {
    command,
    echo: false,
    input,
    width: WIDTH,
    timeout,
    stop,
  }
  .capture()
}

/// Root of the repository, the parent of the package under test.
fn repository() -> Result<PathBuf, CompletionError> {
  let package = env::current_dir()?;
  package
    .parent()
    .map(Path::to_owned)
    .ok_or(CompletionError::OutsideRepository(package))
}

/// Shell command that finds the built examples before anything the host has under the same name.
fn shell(program: &str, repository: &Path) -> Result<Command, CompletionError> {
  let inherited = env::var_os("PATH").unwrap_or_default();
  let examples = repository.join("target/release/examples");
  let search_path = env::join_paths(iter::once(examples).chain(env::split_paths(&inherited)))?;
  let mut command = Command::new(program);
  // The shell draws into our VT102 emulator even when the parent has no terminal.
  let _command: &mut Command = command.env("PATH", search_path).env("TERM", "vt102");
  Ok(command)
}

/// Send everything the shell prints until it exits or nobody listens.
#[allow(
  clippy::single_call_fn,
  reason = "the body of the reader thread, apart from the session that drives the shell"
)]
fn forward_output(mut source: File, sender: &Sender<Vec<u8>>) {
  let mut buffer = [0; 2048];
  while let Ok(length) = source.read(&mut buffer) {
    let chunk = buffer.get(..length).unwrap_or_default();
    if chunk.is_empty() || sender.send(chunk.to_vec()).is_err() {
      break;
    }
  }
}

/// Feed pty output to the emulator until the shell stays silent for `timeout`.
///
/// A `timeout`-long silence after the first chunk is taken to mean "the shell is done for now".
/// Capability probes the shell emits (fish's OSC 11 / XTVERSION / DA1, …) are answered as they
/// arrive, the way a real terminal would, or fish stalls waiting for the replies and never renders.
fn drain_until_idle(output: &Receiver<Vec<u8>>, terminal: &mut Parser, stream: &mut File, timeout: Duration) -> io::Result<()> {
  // An echo-off completion that resolves to a unique match emits nothing at all, so a silent
  // shell is a valid outcome.
  let mut patience = FIRST_BYTE_TIMEOUT;
  while let Ok(chunk) = output.recv_timeout(patience) {
    let reply = terminal_reply(&chunk);
    if !reply.is_empty() {
      stream.write_all(&reply)?;
      stream.flush()?;
    }
    terminal.process(&chunk);
    patience = timeout;
  }
  Ok(())
}

/// Reply to the terminal capability probes a shell sends on startup, the way a real terminal would.
///
/// Modern fish interrogates the terminal — background color (OSC 11), version (XTVERSION), terminfo
/// capabilities (XTGETTCAP), the kitty keyboard protocol, and finally Primary Device Attributes
/// (DA1) as a synchronization barrier — and then blocks until the replies arrive. There is no real
/// terminal behind this scraper, so without answers fish never gets past the probe and renders
/// nothing. zsh, bash and elvish send none of these, so this is a no-op for them.
#[allow(
  clippy::single_call_fn,
  reason = "the probe protocol is pure and tested on its own, apart from the pty I/O that uses it"
)]
fn terminal_reply(output: &[u8]) -> Vec<u8> {
  let mut reply = Vec::new();
  // OSC 11 — background color query
  if split_once(output, b"\x1b]11;?").is_some() {
    reply.extend_from_slice(b"\x1b]11;rgb:0000/0000/0000\x1b\\");
  }
  // XTVERSION
  if split_once(output, b"\x1b[>0q").is_some() {
    reply.extend_from_slice(b"\x1bP>|comptester(0)\x1b\\");
  }
  // XTGETTCAP — report every requested capability as unknown so fish falls back to its defaults
  let mut unread = output;
  while let Some((capability, rest)) = split_once(unread, XTGETTCAP).and_then(|(_, query)| split_once(query, STRING_TERMINATOR)) {
    reply.extend_from_slice(b"\x1bP0+r");
    reply.extend_from_slice(capability);
    reply.extend_from_slice(STRING_TERMINATOR);
    unread = rest;
  }
  // kitty keyboard protocol flags query — report no support
  if split_once(output, b"\x1b[?u").is_some() {
    reply.extend_from_slice(b"\x1b[?0u");
  }
  // Primary Device Attributes (the sync barrier) — answer last, as a VT102-class terminal
  if split_once(output, b"\x1b[0c").is_some() || split_once(output, b"\x1b[c").is_some() {
    reply.extend_from_slice(b"\x1b[?6c");
  }
  reply
}

/// Bytes around a separator.
type Split<'bytes> = (&'bytes [u8], &'bytes [u8]);

/// Bytes before and after the first `needle`.
fn split_once<'bytes>(haystack: &'bytes [u8], needle: &[u8]) -> Option<Split<'bytes>> {
  (0..=haystack.len()).find_map(|start| {
    let (before, candidate) = haystack.split_at_checked(start)?;
    Some((before, candidate.strip_prefix(needle)?))
  })
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::terminal_reply;

  /// Replies compare as raw bytes.
  type ReplyCheck = Result<(), ComparisonFailure<Vec<u8>, Vec<u8>>>;

  #[test]
  fn every_capability_query_gets_an_unknown_reply_before_the_barrier() -> ReplyCheck {
    ensure_eq(
      terminal_reply(b"\x1b[c\x1bP+q696e\x1b\\text\x1bP+q7175\x1b\\"),
      b"\x1bP0+r696e\x1b\\\x1bP0+r7175\x1b\\\x1b[?6c".to_vec(),
      "both capabilities are unknown and device attributes come last",
    )
    .map(drop)
  }

  #[test]
  fn plain_output_gets_no_reply() -> ReplyCheck {
    ensure_eq(terminal_reply(b"% coreutils \x1b[0m"), Vec::new(), "nothing was asked").map(drop)
  }
}
