//! Arguments shells use to talk to the completion mechanism.

use std::ffi::OsStr;

/// Make a completion script for bash
#[allow(
  clippy::single_call_fn,
  reason = "each shell gets its own script in its own language, kept away from the code that tells shells apart"
)]
fn bash_completer(name: &str) -> String {
  format!(
    r#"_bpaf_dynamic_completion()
{{
    line="$1 --bpaf-complete-rev=8 ${{COMP_WORDS[@]:1}}"
    if [[ ${{COMP_WORDS[-1]}} == "" ]]; then
        line="${{line}} \"\""
    fi
    source <( eval ${{line}})
}}
complete -o nosort -F _bpaf_dynamic_completion {name}
"#
  )
}

/// Make a completion script for zsh
#[allow(
  clippy::single_call_fn,
  reason = "zsh finds this script by its first line, so the file is written out as a whole"
)]
fn zsh_completer(name: &str) -> String {
  format!(
    r#"#compdef {name}
local line
line="${{words[1]}} --bpaf-complete-rev=7 ${{words[@]:1}}"
if [[ ${{words[-1]}} == "" ]]; then
    line="${{line}} \"\""
fi
source <(eval ${{line}})

"#
  )
}

/// Make a completion script for fish
#[allow(
  clippy::single_call_fn,
  reason = "fish tells an empty last word from a finished one by comparing the line with its trimmed version"
)]
fn fish_completer(name: &str) -> String {
  format!(
    r#"function _bpaf_dynamic_completion
    set -l current (commandline --tokenize --current-process)
    set -l tmpline --bpaf-complete-rev=10 $current[2..]
    if test (commandline --current-process) != (string trim (commandline --current-process))
        set tmpline $tmpline ""
    end
    eval $current[1] \"$tmpline\" | source
end

complete --no-files --command {name} --arguments '(_bpaf_dynamic_completion)'

"#
  )
}

/// Make a completion script for elvish
// I would love to support elvish better but debugger is not a thing
// and on any error in code it simply replies "no candidates" with no
// obvious way even to print "you are here"...
// https://github.com/elves/elvish/issues/803
#[allow(
  clippy::single_call_fn,
  reason = "elvish has no debugger, so the note about its errors belongs next to the script it is about"
)]
fn elvish_completer(name: &str) -> String {
  format!(
    "set edit:completion:arg-completer[{name}] = {{ |@args| var args = $args[1..];
     eval ({name} --bpaf-complete-rev=11 $@args | slurp) &ns=(ns [&args=$args])
}}
"
  )
}

/// What an argument means for the completion mechanism
#[derive(Debug)]
pub(super) enum Scanned {
  /// Nothing, it's for the parser
  Argument,
  /// Shell wants to complete the rest of arguments
  Revision,
  /// User wants a completion script
  Script(String),
}

/// Looks for arguments used by the completion mechanism
#[derive(Debug)]
pub(super) struct ArgScanner<'a> {
  /// Output format to use, if shell asks for completions
  pub(super) revision: Option<usize>,
  /// Program name
  pub(super) name:     Option<&'a str>,
}

impl ArgScanner<'_> {
  /// Check if an argument is for the completion mechanism
  pub(super) fn check_next(&mut self, os: &OsStr) -> Scanned {
    let Some(arg) = os.to_str() else {
      return Scanned::Argument;
    };
    // this only works when there's a name
    if let Some(name) = self.name {
      match arg {
        "--bpaf-complete-style-zsh" => return Scanned::Script(zsh_completer(name)),
        "--bpaf-complete-style-bash" => return Scanned::Script(bash_completer(name)),
        "--bpaf-complete-style-fish" => return Scanned::Script(fish_completer(name)),
        "--bpaf-complete-style-elvish" => return Scanned::Script(elvish_completer(name)),
        _ => {}
      }
    }
    let Some(revision) = arg.strip_prefix("--bpaf-complete-rev=") else {
      return Scanned::Argument;
    };
    self.revision = revision.parse().ok().or(self.revision);
    Scanned::Revision
  }
}
