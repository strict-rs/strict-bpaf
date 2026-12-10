//! Renderer of the per-feature example pages in `../src/docs2/`.
//!
//! Every page runs the `cases.md` script next to its parsers, so it shows what bpaf really prints.
//! The tests in `tests/pages/` render each page with [`render_page`], see `AGENTS.md`.

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::fmt::Debug;
use std::fs;
use std::io;
use std::iter;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::string::FromUtf8Error;

use bpaf::Args;
use bpaf::OptionParser;
use bpaf::ParseFailure;
use shell_words::ParseError;

/// User name every page is rendered with, whoever runs the tests.
pub const PAGE_USER: &str = "pacak";

/// Directory with a subdirectory for every page: its script and its parsers.
const PAGES: &str = "tests/pages";

/// Directory with the rendered pages that the bpaf documentation includes.
const RENDERED: &str = "../src/docs2";

/// Directory with the workspace examples that `build.rs` built.
const EXAMPLES: &str = env!("DOCS2_EXAMPLES");

/// Closing part of every parser a page shows, it makes the parser a complete program.
const EXAMPLE_MAIN: &str = "
fn main() -> std::process::ExitCode {
  options().run_with(|opts| println!(\"{opts:?}\"))
}
";

/// Why a page could not be rendered.
#[derive(Debug, thiserror::Error)]
pub enum PageError {
  /// The page would include the environment of whoever runs the tests.
  #[error("pages must be rendered with USER set to `{PAGE_USER}`, found `{}`", .0.as_deref().unwrap_or_default().display())]
  Environment(Option<OsString>),
  /// A file could not be read or written, or an example could not be started.
  #[error("can't use {}", .path.display())]
  Io {
    /// File or program that failed.
    path:   PathBuf,
    /// Original failure.
    source: io::Error,
  },
  /// A command line in `cases.md` has unbalanced quotes.
  #[error("can't split the command line `{line}`")]
  CommandLine {
    /// Offending script line.
    line:   String,
    /// Original failure.
    source: ParseError,
  },
  /// A script completes in zsh, and only builds with the `comptester` feature can start it.
  #[cfg(not(feature = "comptester"))]
  #[error("`{0}` is completed in zsh, which needs the `comptester` feature")]
  CompletionDisabled(String),
  /// Shell completion could not be captured.
  #[cfg(feature = "comptester")]
  #[error(transparent)]
  Completion(#[from] comptester::CompletionError),
  /// An example printed something that is not text.
  #[error("example `{page}` printed bytes that are not UTF-8")]
  Output {
    /// Name of the page and of the example.
    page:   String,
    /// Original failure.
    source: FromUtf8Error,
  },
  /// Both styles of the same parser are on the page, and they gave different results.
  #[error("derived parser gives `{derive}`, combinatoric one gives `{combine}`")]
  Disagreement {
    /// Outcome of the derived parser.
    derive:  String,
    /// Outcome of the combinatoric parser.
    combine: String,
  },
}

/// One line of a `cases.md` script.
#[derive(Debug)]
enum Step<'script> {
  /// Run the program with these arguments.
  Run {
    /// Arguments after shell splitting.
    args:  Vec<String>,
    /// Arguments as the page shows them.
    shown: &'script str,
  },
  /// Show what zsh renders after pressing Tab.
  #[cfg(feature = "comptester")]
  Complete(&'script str),
  /// Copy the line to the page.
  Explain(&'script str),
}

impl<'script> TryFrom<&'script str> for Step<'script> {
  type Error = PageError;

  fn try_from(line: &'script str) -> Result<Self, PageError> {
    if let Some(command) = line.strip_prefix('>') {
      let shown = command.trim_start();
      let args = shell_words::split(shown).map_err(|source| PageError::CommandLine {
        line: line.to_owned(),
        source,
      })?;
      return Ok(Self::Run {
        args,
        shown,
      });
    }
    line.strip_prefix("zsh> ").map_or(Ok(Self::Explain(line)), |input| {
      #[cfg(feature = "comptester")]
      {
        Ok(Self::Complete(input))
      }
      #[cfg(not(feature = "comptester"))]
      {
        Err(PageError::CompletionDisabled(input.to_owned()))
      }
    })
  }
}

/// What a page shows before its script, and runs for every `>` line of it.
pub trait Program {
  /// Markdown placed before the script.
  ///
  /// # Errors
  ///
  /// Fails if the source the page shows can't be read.
  fn intro(&self, page: &str) -> Result<String, PageError>;

  /// Block with what a user sees after running the program with `args`, written as `shown`.
  ///
  /// # Errors
  ///
  /// Fails if the program can't be run, or if two parsers on the page give different results.
  fn run(&self, page: &str, args: &[String], shown: &str) -> Result<String, PageError>;
}

/// Style of a parser on a page, and the file next to `cases.md` that holds it.
#[derive(Debug, Clone, Copy)]
pub enum Style {
  /// Combinatoric parser in `combine.rs`.
  Combine,
  /// Derived parser in `derive.rs`.
  Derive,
}

/// What a page does with the imports after a line with nothing but `//`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Imports {
  /// Leave them out.
  Hidden,
  /// Show them.
  Shown,
}

/// Markdown block with the parser of `page` in `style`, finished into a complete program.
///
/// Items from the `shared` file of the page go after the parser.
fn parser_source(style: Style, page: &str, imports: Imports, shared: Option<&str>) -> Result<String, PageError> {
  let directory = Path::new(PAGES).join(page);
  let file = match style {
    Style::Combine => "combine.rs",
    Style::Derive => "derive.rs",
  };
  let mut code = shown_code(&directory.join(file), imports)?;
  if let Some(name) = shared {
    code.push_str("\n\n");
    code.push_str(&shown_code(&directory.join(name), imports)?);
  }
  Ok(format!("\n```no_run\n{code}\n{EXAMPLE_MAIN}```\n\n"))
}

/// Code of a parser module the way a page shows it.
///
/// A line with nothing but `//` is left out. With [`Imports::Hidden`] so are the imports right
/// after it and the blank lines after those, so a page can skip imports the reader already knows
/// about. The formatter keeps imports from the same crate in one block and puts `std` first, so a
/// marker before each block decides which blocks the page shows. Parser modules use `pub(super)` to
/// reach the tests that render them, the page shows `pub`. The workspace lints permit only
/// `single_call_fn` allowances, which say nothing about bpaf, so the page leaves out every
/// `#[allow(…)]` attribute.
fn shown_code(path: &Path, imports: Imports) -> Result<String, PageError> {
  let source = read(path)?;
  let mut visible = Vec::new();
  let mut lines = source.lines().peekable();
  while let Some(line) = lines.next() {
    if line == "//" {
      let block = iter::from_fn(|| lines.next_if(|next| next.starts_with("use "))).collect::<Vec<_>>();
      while lines.next_if(|next| next.is_empty()).is_some() {}
      if imports == Imports::Shown {
        visible.extend(block.into_iter().map(str::to_owned));
        visible.push(String::new());
      }
    } else if line.trim_start().starts_with("#[allow(") {
      // the formatter can spread an attribute over several lines, it ends with `)]`
      let mut last = line;
      while !last.ends_with(")]")
        && let Some(next) = lines.next()
      {
        last = next;
      }
    } else {
      visible.push(line.replace("pub(super) ", "pub "));
    }
  }
  Ok(visible.join("\n"))
}

/// Page with a single parser.
#[derive(Debug)]
pub struct Single<T> {
  /// Style of the parser.
  pub style:   Style,
  /// Function that makes the parser.
  pub options: fn() -> OptionParser<T>,
  /// What to do with its imports.
  pub imports: Imports,
}

impl<T: Debug> Program for Single<T> {
  fn intro(&self, page: &str) -> Result<String, PageError> {
    parser_source(self.style, page, self.imports, None)
  }

  fn run(&self, _page: &str, args: &[String], shown: &str) -> Result<String, PageError> {
    Ok(parser_block(&(self.options)(), args, shown))
  }
}

/// Page with a derived and a combinatoric parser that must give the same results.
#[derive(Debug)]
pub struct Both<D, C> {
  /// Function that makes the derived parser.
  pub derive:  fn() -> OptionParser<D>,
  /// Function that makes the combinatoric parser.
  pub combine: fn() -> OptionParser<C>,
  /// File with the items both parsers use.
  pub shared:  Option<&'static str>,
}

impl<D: Debug, C: Debug> Program for Both<D, C> {
  fn intro(&self, page: &str) -> Result<String, PageError> {
    let combine = parser_source(Style::Combine, page, Imports::Hidden, self.shared)?;
    let derive = parser_source(Style::Derive, page, Imports::Hidden, self.shared)?;
    Ok(format!(
      "<details><summary>Combinatoric example</summary>\n{combine}</details>\n<details><summary>Derive \
       example</summary>\n{derive}</details>\n"
    ))
  }

  fn run(&self, _page: &str, args: &[String], shown: &str) -> Result<String, PageError> {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    let derive_options = (self.derive)();
    let derive = rust_value(&derive_options.run_inner(words.as_slice()));
    let combine = rust_value(&(self.combine)().run_inner(words.as_slice()));
    if derive != combine {
      return Err(PageError::Disagreement {
        derive,
        combine,
      });
    }
    Ok(parser_block(&derive_options, args, shown))
  }
}

/// Page for the workspace example with the same name, run as a program.
#[derive(Debug, Clone, Copy)]
pub struct Example;

impl Program for Example {
  fn intro(&self, page: &str) -> Result<String, PageError> {
    let source = read(&Path::new("../examples").join(page).with_extension("rs"))?;
    Ok(format!(
      "<details><summary><tt>examples/{page}.rs</tt></summary>\n\n```no_run\n{source}\n```\n\n</details>\n\n"
    ))
  }

  fn run(&self, page: &str, args: &[String], shown: &str) -> Result<String, PageError> {
    let program = Path::new(EXAMPLES).join(page);
    let output = Command::new(&program)
      .args(args)
      // examples color their messages on a terminal that can show colors, pages are the same everywhere
      .env("FORCE_COLOR", "0")
      .env("NO_COLOR", "1")
      .output()
      .map_err(|source| PageError::Io {
        path: program,
        source,
      })?;
    let text = String::from_utf8([output.stdout, output.stderr].concat()).map_err(|source| PageError::Output {
      page: page.to_owned(),
      source,
    })?;
    Ok(format!(
      "\n<pre>\n$ {page} {}\n{}\n</pre>\n\n",
      escape(shown),
      escape(text.trim_end())
    ))
  }
}

/// Value the way Rust developers are used to see it.
///
/// Pages explain what ends up in the fields of a user type, and `Debug` is the only thing all of
/// those types have in common.
fn rust_value(parsed: &impl Debug) -> String {
  fmt::from_fn(|f| parsed.fmt(f)).to_string()
}

/// Block with what a user sees after running the parser with `args`, written as `shown`.
fn parser_block<T: Debug>(options: &OptionParser<T>, args: &[String], shown: &str) -> String {
  let words = args.iter().map(String::as_str).collect::<Vec<_>>();
  let output = match options.run_inner(Args::from(words.as_slice()).set_name("app")) {
    Ok(parsed) => rust_value(&parsed),
    Err(ParseFailure::Stdout(doc, full)) => doc.render_html(full, true),
    Err(ParseFailure::Stderr(doc)) => format!("<b>Error:</b> {}", doc.render_html(true, true)),
    Err(ParseFailure::Completion(script)) => script,
  };
  format!("\n<div class='bpaf-doc'>\n$ app {shown}<br>\n{output}\n</div>\n\n")
}

/// Text with the characters that HTML reads as markup escaped.
fn escape(text: &str) -> String {
  text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Read a file, naming it in the failure.
fn read(path: &Path) -> Result<String, PageError> {
  fs::read_to_string(path).map_err(|source| PageError::Io {
    path: path.to_owned(),
    source,
  })
}

/// Files a page is made from, and the file it becomes.
#[derive(Debug, Clone, Copy)]
pub struct Page<'a> {
  /// Name of the rendered page.
  pub name:   &'a str,
  /// Directory with the parsers and the script, or the example with this name.
  pub source: &'a str,
  /// File with the script.
  pub script: &'a str,
}

/// Render a page from its script, and write it to `../src/docs2/<name>.md` if it changed.
///
/// # Errors
///
/// Fails unless `USER` is [`PAGE_USER`], when a file of the page can't be read or written, and
/// when a line of the script can't be shown.
pub fn render_page(files: &Page<'_>, program: &impl Program) -> Result<(), PageError> {
  let Page {
    name,
    source: origin,
    script: script_file,
  } = *files;
  let user = env::var_os("USER");
  if user.as_deref().is_none_or(|found| found != PAGE_USER) {
    return Err(PageError::Environment(user));
  }
  let script = read(&Path::new(PAGES).join(origin).join(script_file))?;
  let mut page = format!("{}<details><summary>Output</summary>\n\n", program.intro(origin)?);
  for line in script.lines() {
    let block = match Step::try_from(line)? {
      Step::Run {
        args,
        shown,
      } => program.run(origin, &args, shown)?,
      #[cfg(feature = "comptester")]
      Step::Complete(input) => {
        let typed = input.trim_end_matches("\\t");
        let screen = comptester::zsh_comptest_with(&format!("{typed}\t"), comptester::DOC_WIDTH)?;
        format!("\n<pre>\n% {typed}\\t\n{screen}\n</pre>\n\n")
      }
      Step::Explain(text) => format!("{text}\n"),
    };
    page.push_str(&block);
  }
  page.push_str("</details>");
  let path = Path::new(RENDERED).join(name).with_extension("md");
  if fs::read_to_string(&path).is_ok_and(|current| current == page) {
    return Ok(());
  }
  fs::write(&path, page).map_err(|source| PageError::Io {
    path,
    source,
  })
}

#[cfg(test)]
mod tests {
  use std::fmt::Debug;

  use bpaf::Parser as _;
  use bpaf::pure;
  use strict_test_support::ensure_that;

  use super::Both;
  use super::PageError;
  use super::Program as _;
  use super::Step;

  #[test]
  fn command_lines_are_split_the_way_a_shell_splits_them() -> Result<(), impl Debug> {
    ensure_that(
      Step::try_from("> --name 'two words'"),
      "quotes keep the words together",
      |step| matches!(*step, Ok(Step::Run { ref args, shown }) if *args == ["--name", "two words"] && shown == "--name 'two words'"),
    )
    .map(drop)
  }

  #[test]
  fn unbalanced_quotes_are_refused() -> Result<(), impl Debug> {
    ensure_that(
      Step::try_from("> --name 'two words"),
      "the line can't be split",
      |step| matches!(*step, Err(PageError::CommandLine { ref line, .. }) if line == "> --name 'two words"),
    )
    .map(drop)
  }

  #[test]
  fn other_lines_are_copied() -> Result<(), impl Debug> {
    ensure_that(
      Step::try_from("Prose with a [link](crate::Parser)"),
      "prose is not a command",
      |step| matches!(*step, Ok(Step::Explain("Prose with a [link](crate::Parser)"))),
    )
    .map(drop)
  }

  #[cfg(feature = "comptester")]
  #[test]
  fn completion_lines_are_typed_into_zsh() -> Result<(), impl Debug> {
    ensure_that(Step::try_from("zsh> app --j\\t"), "the line is typed into zsh", |step| {
      matches!(*step, Ok(Step::Complete("app --j\\t")))
    })
    .map(drop)
  }

  #[cfg(not(feature = "comptester"))]
  #[test]
  fn completion_lines_need_the_comptester_feature() -> Result<(), impl Debug> {
    ensure_that(
      Step::try_from("zsh> app --j\\t"),
      "nothing can start zsh",
      |step| matches!(*step, Err(PageError::CompletionDisabled(ref input)) if input == "app --j\\t"),
    )
    .map(drop)
  }

  #[test]
  fn parsers_that_agree_show_one_block() -> Result<(), impl Debug> {
    let page = Both {
      derive:  || pure(true).to_options(),
      combine: || pure(true).to_options(),
      shared:  None,
    };
    ensure_that(
      page.run("agreement", &[], ""),
      "the page shows the parsed value once",
      |block| matches!(*block, Ok(ref text) if text == "\n<div class='bpaf-doc'>\n$ app <br>\ntrue\n</div>\n\n"),
    )
    .map(drop)
  }

  #[test]
  fn parsers_that_disagree_are_refused() -> Result<(), impl Debug> {
    let page = Both {
      derive:  || pure(true).to_options(),
      combine: || pure(false).to_options(),
      shared:  None,
    };
    ensure_that(
      page.run("disagreement", &[], ""),
      "both outcomes are kept",
      |block| matches!(*block, Err(PageError::Disagreement { ref derive, ref combine }) if derive == "Ok(true)" && combine == "Ok(false)"),
    )
    .map(drop)
  }
}
