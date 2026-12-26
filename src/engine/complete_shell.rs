//! Output formats for different shells.

use std::borrow::Cow;
use std::fmt;
use std::fmt::Write as _;
use std::iter;

use super::args::State;
use super::complete_gen::ShowComp;
use super::error::Error;
use super::meta::Meta;
use super::parser::Parser;

/// Text quoted for a shell
struct Shell<'a>(&'a str);

impl fmt::Display for Shell<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_char('\'')?;
    for letter in self.0.chars() {
      if letter == '\'' {
        f.write_str("'\\''")?;
      } else {
        f.write_char(letter)?;
      }
    }
    f.write_char('\'')
  }
}

/// Shell specific completion
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum ShellComp {
  /// A file or directory name with an optional file mask.
  ///
  /// For bash filemask should start with `*.` or contain only the
  /// extension
  File {
    /// Optional filemask to use, no spaces, no tabs
    mask: Option<&'static str>,
  },

  /// Similar to `File` but limited to directories only
  /// For bash filemask should start with `*.` or contain only the
  /// extension
  Dir {
    /// Optional filemask to use, no spaces, no tabs
    mask: Option<&'static str>,
  },

  /// You can also specify a raw value to use for each supported shell, see [`RawShellComp`]
  Raw(&'static RawShellComp),

  /// Don't produce anything at all from this parser - can be useful if you want to compose
  /// bpaf completion with shell completion
  Nothing,
}

/// Raw completion code for each supported shell, used by [`ShellComp::Raw`]
///
/// The shell runs this code while it completes a value. An empty string suggests nothing in that
/// shell.
///
/// See `raw_completion` in examples for a complete program.
///
/// ```rust
/// # use bpaf::*;
/// static USERS: RawShellComp = RawShellComp {
///   bash:   r#"COMPREPLY+=( $(compgen -u -- "${COMP_WORDS[COMP_CWORD]}") )"#,
///   zsh:    "_users",
///   fish:   "__fish_complete_users",
///   elvish: "",
/// };
///
/// fn owner() -> impl Parser<String> {
///   long("owner").argument("USER").complete_shell(&ShellComp::Raw(&USERS))
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct RawShellComp {
  /// Code for `bash`, adds completions to `COMPREPLY`
  /// <https://www.gnu.org/software/bash/manual/html_node/Command-Line-Editing.html>
  pub bash: &'static str,

  /// Code for `zsh`, calls functions of its completion system
  /// <https://zsh.sourceforge.io/Doc/Release/Completion-System.html>
  pub zsh: &'static str,

  /// Code for `fish`, prints completions one per line, with an optional description after a tab
  /// <https://fishshell.com/docs/current/completions.html>
  pub fish: &'static str,

  /// Code for `elvish`, outputs completions as values, `$args` contains arguments typed so far
  /// <https://elv.sh/ref/edit.html#completion-api>
  pub elvish: &'static str,
}

/// Parser that inserts static shell completion into bpaf's dynamic shell completion
#[doc(hidden)]
#[derive(Debug)]
pub struct CompleteShell<P> {
  /// Parser for the value
  pub(super) inner: P,
  /// Completion to use
  pub(super) op:    ShellComp,
}

impl<P, T> Parser<T> for CompleteShell<P>
where
  P: Parser<T> + Sized,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    // same as with ParseComp the goal is to replace metavars added by inner parser
    // with a completion that would call a bash script.
    // unlike ParseComp we don't care if inner parser succeeds
    let (outcome, added) = args.isolate_comps(|state| self.inner.eval(state));

    let depth = args.depth();
    if let Some(comp) = args.comp_mut() {
      for candidate in added {
        comp.push_replaced(candidate, &self.op, depth);
      }
    }
    outcome
  }

  fn meta(&self) -> Meta {
    self.inner.meta()
  }
}

/// Text in the format of [`Shell`]
fn quote(text: &str) -> String {
  Shell(text).to_string()
}

/// Commands that add completions to zsh
#[allow(
  clippy::single_call_fn,
  reason = "one function per shell keeps the quirks of its completion builtins together, here it is `compadd`"
)]
pub(super) fn render_zsh(items: &[ShowComp<'_>], ops: &[ShellComp], full_lit: &str) -> String {
  if items.is_empty() && ops.is_empty() {
    return format!("compadd -- {full_lit}\n");
  }

  let commands = ops.iter().map(|op| match *op {
    ShellComp::File {
      mask: None,
    } => "_files\n".to_owned(),
    ShellComp::File {
      mask: Some(mask),
    } => format!("_files -g {}\n", Shell(mask)),
    ShellComp::Dir {
      mask: None,
    } => "_files -/\n".to_owned(),
    ShellComp::Dir {
      mask: Some(mask),
    } => format!("_files -/ -g {}\n", Shell(mask)),
    ShellComp::Raw(raw) => format!("{}\n", raw.zsh),
    ShellComp::Nothing => String::new(),
  });

  if let [ref single] = *items {
    if !single.subst.is_empty() {
      return format!("compadd -- {}\n", Shell(&single.subst));
    }
    let placeholder = format!("compadd -- {}\ncompadd ''\n", Shell(&single.pretty));
    return commands.chain([placeholder]).collect();
  }

  let candidates = items.iter().map(|candidate| {
    let descr = quote(&candidate.to_string());
    let subst = Shell(&candidate.subst);
    candidate.extra.group.as_deref().map(Shell).map_or_else(
      // it seems sorting as well as not sorting is done in a group,
      // by default group contains just one element so and `-o nosort`
      // does nothing, while `-V whatever` stops sorting...
      || format!("descr=({descr})\ncompadd -l -V nosort -d descr -- {subst}\n"),
      |group| format!("descr=({descr})\ncompadd -l -d descr -V {group} -X {group} -- {subst}\n"),
    )
  });
  commands.chain(["local -a descr\n".to_owned()]).chain(candidates).collect()
}

/// Make a file mask bash understands
///
/// Bash is strange when it comes to completion - rather than taking
/// a glob - `_filedir` takes an extension which it later to include uppercase
/// version as well and to include "*." in front. For compatibility with
/// zsh and other shells - this code strips "*." from the beginning....
///
/// Second difference between bash and zsh is that if you are trying to
/// allow for multiple extensions zsh takes a sane "*.(foo|bar|baz)" approach,
/// while bash wants it to be "@(foo|bar|baz)"
///
/// This doesn't cover all the possible masks, I suspect that the right way of
/// handling this would be ignoring the shell machinery and handling masks on the
/// Rust side... But for now try this
fn bash_mask(mask: &str) -> String {
  let extension = mask.strip_prefix("*.").unwrap_or(mask);
  let adjusted = if extension.starts_with('(') {
    Cow::Owned(format!("@{extension}"))
  } else {
    Cow::Borrowed(extension)
  };
  quote(&adjusted)
}

/// Commands that add completions to bash
#[allow(
  clippy::single_call_fn,
  reason = "bash has no groups and no descriptions, both are emulated here with extra elements of `COMPREPLY`"
)]
pub(super) fn render_bash(items: &[ShowComp<'_>], ops: &[ShellComp], full_lit: &str) -> String {
  if items.is_empty() && ops.is_empty() {
    return format!("COMPREPLY+=({})\n", Shell(full_lit));
  }

  let init = "local cur prev words cword ; _init_completion || return ;";
  let mut out = ops
    .iter()
    .map(|op| match *op {
      ShellComp::File {
        mask: None,
      } => format!("{init} _filedir"),
      ShellComp::File {
        mask: Some(mask),
      } => format!("{init} _filedir {}\n", bash_mask(mask)),
      ShellComp::Dir {
        mask: None,
      } => format!("{init} _filedir -d"),
      ShellComp::Dir {
        mask: Some(mask),
      } => format!("{init} _filedir -d {}\n", bash_mask(mask)),
      ShellComp::Raw(raw) => format!("{}\n", raw.bash),
      ShellComp::Nothing => String::new(),
    })
    .collect::<Vec<_>>();

  if let [ref single] = *items {
    out.push(if single.subst.is_empty() {
      format!("COMPREPLY+=( {} '')\n", Shell(&single.pretty))
    } else {
      format!("COMPREPLY+=( {} )\n\n", Shell(&single.subst))
    });
    return out.concat();
  }

  let mut previous = "";
  for candidate in items {
    if let Some(group) = candidate.extra.group.as_deref()
      && previous != group
    {
      previous = group;
      out.push(format!("COMPREPLY+=({})\n", Shell(group)));
    }
    out.push(format!("COMPREPLY+=({})\n", quote(&candidate.to_string())));
  }
  out.concat()
}

/// Text in double quotes with special characters escaped for completion diagnostics.
fn quoted(text: &str) -> String {
  let escaped = text.split('\'').map(|part| part.escape_debug().to_string()).collect::<Vec<_>>();
  format!("\"{}\"", escaped.join("'"))
}

/// Describe shell completion the way tests expect it
#[allow(
  clippy::single_call_fn,
  reason = "the textual form of every variant is what existing tests of user parsers compare against"
)]
fn describe(op: &ShellComp) -> String {
  let show_mask = |mask: Option<&str>| mask.map_or_else(|| "None".to_owned(), |text| format!("Some({})", quoted(text)));
  match *op {
    ShellComp::File {
      mask,
    } => format!("File {{ mask: {} }}\n", show_mask(mask)),
    ShellComp::Dir {
      mask,
    } => format!("Dir {{ mask: {} }}\n", show_mask(mask)),
    ShellComp::Raw(&RawShellComp {
      bash,
      zsh,
      fish,
      elvish,
    }) => {
      let [bash_text, zsh_text, fish_text, elvish_text] = [bash, zsh, fish, elvish].map(quoted);
      format!("Raw {{ bash: {bash_text}, zsh: {zsh_text}, fish: {fish_text}, elvish: {elvish_text} }}\n")
    }
    ShellComp::Nothing => "Nothing\n".to_owned(),
  }
}

/// Everything there's to know about completions, used by tests
#[allow(
  clippy::single_call_fn,
  reason = "tests of user parsers rely on this format with all the fields, no shell can read it"
)]
pub(super) fn render_test(items: &[ShowComp<'_>], ops: &[ShellComp], lit: &str) -> String {
  if items.is_empty() && ops.is_empty() {
    return format!("{lit}\n");
  }
  if let [ref single] = *items
    && ops.is_empty()
    && !single.subst.is_empty()
  {
    return single.subst.clone();
  }

  let candidates = items.iter().map(|candidate| {
    let group = candidate.extra.group.as_deref().unwrap_or_default();
    let help = candidate.extra.help.as_deref().unwrap_or_default();
    format!("{}\t{}\t{group}\t{help}\n", candidate.subst, candidate.pretty)
  });
  candidates.chain(["\n".to_owned()]).chain(ops.iter().map(describe)).collect()
}

/// Regular expression for paths that fit a file mask
///
/// fish and elvish list files without any masks, so the list is filtered afterwards. Directories
/// stay in the list, files that fit the mask can be inside of them. Lines from fish can have a
/// description after a tab.
fn mask_regex(mask: &str) -> String {
  let extension = mask.strip_prefix("*.").unwrap_or(mask);
  let pattern = extension
    .chars()
    .map(|letter| match letter {
      '(' => "(?:".to_owned(),
      ')' | '|' => letter.to_string(),
      '*' => ".*".to_owned(),
      '?' => ".".to_owned(),
      _ if letter.is_ascii_punctuation() => format!("\\{letter}"),
      _ => letter.to_string(),
    })
    .collect::<String>();
  format!("(?:/|\\.(?:{pattern}))(?:\\t|$)")
}

/// Text quoted for fish
fn fish_quote(text: &str) -> String {
  format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Text quoted for elvish
fn elvish_quote(text: &str) -> String {
  format!("'{}'", text.replace('\'', "''"))
}

/// Command that lists files in fish
const FISH_FILES: &str = "__fish_complete_path (commandline -ct)";

/// Commands that print completions in fish
#[allow(
  clippy::single_call_fn,
  reason = "fish takes completions from printed lines and lists any files when there's nothing else to suggest"
)]
pub(super) fn render_fish(items: &[ShowComp<'_>], ops: &[ShellComp], full_lit: &str) -> String {
  let print = |text: &str| format!("printf '%s\\n' {}\n", fish_quote(text));
  if items.is_empty() && ops.is_empty() {
    return print(full_lit);
  }

  // placeholders have nothing to insert
  let visible = items.iter().rev().filter(|candidate| !candidate.subst.is_empty());
  let candidates = visible
    .map(|candidate| {
      let subst = &candidate.subst;
      candidate
        .extra
        .help
        .as_ref()
        .map_or_else(|| print(subst), |help| print(&format!("{subst}\t{help}")))
    })
    .collect::<String>();
  if candidates.is_empty() && ops.is_empty() {
    return format!("{FISH_FILES}\n");
  }

  let commands = ops.iter().map(|op| match *op {
    ShellComp::File {
      mask: None,
    } => format!("{FISH_FILES}\n"),
    ShellComp::File {
      mask: Some(mask),
    } => format!(
      "{FISH_FILES} | string match --regex --entire -- {}\n",
      fish_quote(&mask_regex(mask))
    ),
    ShellComp::Dir {
      ..
    } => "__fish_complete_directories (commandline -ct)\n".to_owned(),
    ShellComp::Raw(raw) => format!("{}\n", raw.fish),
    ShellComp::Nothing => String::new(),
  });
  iter::once(candidates).chain(commands).collect()
}

/// Commands that output completions in elvish
///
/// `word` is the whole word user wants to complete, `text` is the part of it that belongs to the
/// value: `--file=src/` and `src/`.
#[allow(
  clippy::single_call_fn,
  reason = "elvish replaces the whole word, so names of files need the name of an argument in front of them"
)]
pub(super) fn render_elvish(items: &[ShowComp<'_>], ops: &[ShellComp], word: &str, text: &str) -> String {
  let is_single = items.len() == 1;
  let candidates = items.iter().map(|candidate| {
    let subst = &candidate.subst;
    let inserted = elvish_quote(subst);
    // menu has one line for every completion
    let summary = candidate.extra.help.as_deref().and_then(|help| help.lines().next());
    match summary {
      Some(help) if !is_single => {
        let display = elvish_quote(&format!("{subst:19} {help}"));
        format!("edit:complex-candidate {inserted} &display={display}\n")
      }
      _ => format!("edit:complex-candidate {inserted}\n"),
    }
  });

  let prefix = elvish_quote(word.strip_suffix(text).unwrap_or_default());
  let path = elvish_quote(text);
  let files = |regex: &str| {
    let accepted = elvish_quote(regex);
    format!(
      "use re; edit:complete-filename {path} | each {{|found| if (re:match {accepted} $found[stem]) {{ edit:complex-candidate \
       {prefix}$found[stem] &code-suffix=$found[code-suffix] &display=$found[display] }} }}\n"
    )
  };
  let commands = ops.iter().map(|op| match *op {
    ShellComp::File {
      mask,
    } => files(&mask.map_or_default(mask_regex)),
    ShellComp::Dir {
      ..
    } => files("/$"),
    ShellComp::Raw(raw) => format!("{}\n", raw.elvish),
    ShellComp::Nothing => String::new(),
  });
  candidates.chain(commands).collect()
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::bash_mask;
  use super::elvish_quote;
  use super::fish_quote;
  use super::mask_regex;
  use super::quote;

  /// Result of comparing several texts.
  type Texts = Result<(), ComparisonFailure<Vec<String>, Vec<&'static str>>>;

  #[test]
  fn quotes_for_shells() -> Result<(), ComparisonFailure<String, String>> {
    let quoted = [quote("it's"), bash_mask("*.toml"), bash_mask("*.(toml|md)"), bash_mask("toml")];
    ensure_eq(
      quoted.join(" "),
      ["'it'\\''s'", "'toml'", "'@(toml|md)'", "'toml'"].join(" "),
      "quotes are escaped and masks turn into extensions",
    )
    .map(drop)
  }

  #[test]
  fn quotes_for_fish_and_elvish() -> Texts {
    ensure_eq(
      vec![fish_quote(r"it's \d"), elvish_quote(r"it's \d")],
      vec![r"'it\'s \\d'", r"'it''s \d'"],
      "fish escapes backslashes too, elvish only doubles quotes",
    )
    .map(drop)
  }

  #[test]
  fn masks_turn_into_regular_expressions() -> Texts {
    ensure_eq(
      ["toml", "*.(md|toml)", "*.tar.g?"].map(mask_regex).to_vec(),
      vec![
        r"(?:/|\.(?:toml))(?:\t|$)",
        r"(?:/|\.(?:(?:md|toml)))(?:\t|$)",
        r"(?:/|\.(?:tar\.g.))(?:\t|$)",
      ],
      "only groups and wildcards have a special meaning in a mask",
    )
    .map(drop)
  }
}
