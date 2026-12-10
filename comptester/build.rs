//! Builds the examples under test and generates shell configuration that completes them.

use std::env;
use std::fs;
use std::fs::Permissions;
use std::io;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Command;
use std::process::ExitStatus;
use std::string::FromUtf8Error;

use thiserror::Error;

/// Workspace examples driven by `tests/shells/` and the documentation generator.
const EXAMPLES: [&str; 5] = ["coreutils", "derive_show_asm", "filenames", "raw_completion", "simple_dynamic"];

/// Why the shell configuration could not be generated.
#[derive(Debug, Error)]
enum BuildError {
  /// A file, directory or process could not be used.
  #[error(transparent)]
  Io(#[from] io::Error),
  /// The examples failed to build.
  #[error("building the examples failed with {0}")]
  Examples(ExitStatus),
  /// An example printed a completion script that is not valid UTF-8.
  #[error(transparent)]
  Script(#[from] FromUtf8Error),
}

/// Cargo command for the release build of `bpaf`.
fn cargo(subcommand: &str) -> Command {
  let mut command = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
  let _command: &mut Command = command.args([subcommand, "--release", "--package=bpaf"]);
  command
}

/// Completion script an example prints for `shell`.
fn completion_script(example: &str, shell: &str) -> Result<String, BuildError> {
  let output = cargo("run")
    .args(["--example", example, "--"])
    .arg(format!("--bpaf-complete-style-{shell}"))
    .output()?;
  String::from_utf8(output.stdout).map_err(BuildError::from)
}

/// Completion scripts of every example for a shell that keeps them in one file.
fn combined_scripts(shell: &str) -> Result<String, BuildError> {
  EXAMPLES.into_iter().map(|example| completion_script(example, shell)).collect()
}

fn main() -> Result<(), BuildError> {
  let mut directives = io::stdout().lock();
  for input in ["../src", "../bpaf_derive/src", "../examples", "build.rs"] {
    writeln!(directives, "cargo::rerun-if-changed={input}")?;
  }

  let status = cargo("build")
    .args(EXAMPLES.into_iter().flat_map(|name| ["--example", name]))
    .status()?;
  if !status.success() {
    return Err(BuildError::Examples(status));
  }

  let dotfiles = env::current_dir()?.join("../dotfiles");
  let zsh = dotfiles.join("zdotdir");
  let zsh_functions = zsh.join("functions");
  let fish = dotfiles.join("fish");
  let fish_completions = fish.join("completions");
  let elvish = dotfiles.join("elvish");
  for directory in [&zsh_functions, &fish_completions, &elvish] {
    fs::create_dir_all(directory)?;
  }
  // `compinit` refuses functions from a directory that others can write to, or whose parent they
  // can write to, and the checkout can be group-writable.
  for directory in [&zsh, &zsh_functions] {
    fs::set_permissions(directory, Permissions::from_mode(0o700))?;
  }

  let functions = zsh_functions.display();
  let bash_scripts = combined_scripts("bash")?;
  let elvish_scripts = combined_scripts("elvish")?;
  let write = |directory: &Path, name: &str, text: &str| fs::write(directory.join(name), text);
  write(&dotfiles, ".bashrc", &format!("PS1='% '\n. /etc/bash_completion\n{bash_scripts}\n"))?;
  write(
    &zsh,
    ".zshenv",
    // tests run in parallel, `-D` keeps them from sharing a dump file
    &format!("fpath=($fpath {functions})\nautoload -U +X compinit && compinit -D\nPS1='%% '\n"),
  )?;
  write(
    &fish,
    "config.fish",
    "fish_config theme choose None\nset -U fish_greeting \"\"\nfunction fish_title\nend\nfunction fish_prompt\n    printf '%% '\nend\n",
  )?;
  write(
    &elvish,
    "rc.elv",
    &format!("set edit:rprompt = (constantly \"\")\nset edit:prompt = (constantly \"% \")\n{elvish_scripts}"),
  )?;
  for name in EXAMPLES {
    write(&zsh_functions, &format!("_{name}"), &completion_script(name, "zsh")?)?;
    write(&fish_completions, &format!("{name}.fish"), &completion_script(name, "fish")?)?;
  }
  Ok(())
}
