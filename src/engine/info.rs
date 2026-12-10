//! Parser with everything needed to run it

#[cfg(feature = "docgen")]
use std::collections::VecDeque;
use std::process::ExitCode;
use std::process::Termination;

use super::args::Args;
use super::args::Interruption;
use super::args::State;
use super::buffer::Block;
use super::buffer::Doc;
#[cfg(feature = "autocomplete")]
use super::complete_gen::check_complete;
use super::cx::Cx;
use super::error::Error;
use super::error::InvariantViolation;
use super::error::Message;
use super::error::ParseFailure;
use super::error::RunFailure;
#[cfg(feature = "docgen")]
use super::manpage::Section;
#[cfg(feature = "docgen")]
use super::manpage::manpage;
use super::meta::Meta;
#[cfg(feature = "docgen")]
use super::meta_help::HelpItem;
#[cfg(feature = "docgen")]
use super::meta_help::HelpItems;
use super::meta_help::render_help;
#[cfg(feature = "docgen")]
use super::meta_help::write_help_items;
use super::params::Command;
use super::params::Named;
use super::parser::Parser;
use super::parser::short;

/// Information about the parser
///
/// No longer public, users are only interacting with it via [`OptionParser`]
#[derive(Debug, Clone)]
#[doc(hidden)]
pub struct Info {
  /// version field, see [`version`](OptionParser::version)
  version:           Option<Doc>,
  /// Custom description field, see [`descr`](OptionParser::descr)
  pub(super) descr:  Option<Doc>,
  /// Custom header field, see [`header`](OptionParser::header)
  pub(super) header: Option<Doc>,
  /// Custom footer field, see [`footer`](OptionParser::footer)
  pub(super) footer: Option<Doc>,
  /// Custom usage field, see [`usage`](OptionParser::usage)
  pub(super) usage:  Option<Doc>,
  /// Names of the help flag, see [`help_parser`](OptionParser::help_parser)
  help_arg:          Cx<Named>,
  /// Names of the version flag, see [`version_parser`](OptionParser::version_parser)
  version_arg:       Cx<Named>,
  /// Show help message if there are no arguments, see [`fallback_to_usage`](OptionParser::fallback_to_usage)
  help_if_no_args:   bool,
  /// Width of a help message, see [`max_width`](OptionParser::max_width)
  max_width:         usize,
}

impl Default for Info {
  fn default() -> Self {
    Self {
      version:         None,
      descr:           None,
      header:          None,
      footer:          None,
      usage:           None,
      help_arg:        short('h').long("help").help("Prints help information"),
      version_arg:     short('V').long("version").help("Prints version information"),
      help_if_no_args: false,
      max_width:       100,
    }
  }
}

impl Info {
  /// Parser for the help flag
  fn help_parser(&self) -> impl Parser<()> {
    self.help_arg.clone().req_flag(())
  }

  /// Parser for the version flag
  fn version_parser(&self) -> impl Parser<()> {
    self.version_arg.clone().req_flag(())
  }

  /// Look for a help or a version flag
  fn extra_params(&self, args: &mut State) -> Option<ExtraParams> {
    let help = self.help_parser();
    if help.eval(args).is_ok() {
      return Some(ExtraParams::Help(help.eval(args).is_ok()));
    }
    let version = self.version.as_ref()?;
    self.version_parser().eval(args).ok()?;
    Some(ExtraParams::Version(version.clone()))
  }

  /// Description of help and version flags
  pub(super) fn help_meta(&self) -> Meta {
    let help = self.help_parser().meta();
    if self.version.is_some() {
      Meta::And(vec![help, self.version_parser().meta()])
    } else {
      help
    }
  }
}

/// Flags every parser has
#[derive(Clone, Debug)]
enum ExtraParams {
  /// User wants a help message, possibly a detailed one
  Help(bool),
  /// User wants to know the version
  Version(Doc),
}

/// Ready to run [`Parser`] with additional information attached
///
/// Created with [`to_options`](Parser::to_options)
///
/// In addition to the inner parser `OptionParser` contains documentation about a program or a
/// subcommand as a whole, version, custom usage, if specified, and handles custom parsers for
/// `--version` and `--help` flags.
#[derive(Debug)]
pub struct OptionParser<T> {
  /// Parser itself
  pub(super) inner: Box<dyn Parser<T>>,
  /// Documentation
  pub(super) info:  Info,
}

impl<T> OptionParser<T> {
  /// Execute the [`OptionParser`], extract a parsed value or print some diagnostic
  ///
  /// [`run_with`](OptionParser::run_with) also takes care of the exit code. Use `run` when the program needs the
  /// value outside of a closure, for example in an `async` function, or inspects the failure.
  ///
  /// # Usage
  /// ```no_run
  /// use std::process::ExitCode;
  ///
  /// # use bpaf::*;
  /// /// Parses number of repetitions of `-v` on a command line
  /// fn verbosity() -> OptionParser<usize> {
  ///   let parser = short('v').req_flag(()).many().map(|xs| xs.len());
  ///
  ///   parser.to_options().descr("Takes verbosity flag and does nothing else")
  /// }
  ///
  /// fn main() -> ExitCode {
  ///   let verbosity: usize = match verbosity().run() {
  ///     Ok(verbosity) => verbosity,
  ///     Err(failure) => return failure.exit_code(),
  ///   };
  ///   # drop(verbosity);
  ///   ExitCode::SUCCESS
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// By the time you get [`RunFailure`] user can see a help message, completion, or a parsing
  /// error. The program should stop with [`exit_code`](RunFailure::exit_code).
  pub fn run(self) -> Result<T, RunFailure>
  where
    Self: Sized,
  {
    self.run_inner(Args::current_args()).map_err(|failure| {
      let written = failure.print_message(self.info.max_width);
      RunFailure {
        failure,
        written,
      }
    })
  }

  /// Execute the [`OptionParser`], run `program` with the parsed value and get the exit code
  ///
  /// `program` can return everything `main` can: `()`, an [`ExitCode`], or a [`Result`]. The exit
  /// code means the same as if `main` returned that value.
  ///
  /// Without a value `run_with` prints a help message, completion, or a parsing error, and doesn't
  /// call `program`. Help and completion are a success, a parsing error is a failure. So is a
  /// message that can't be printed.
  ///
  /// # Usage
  /// ```no_run
  /// use std::process::ExitCode;
  ///
  /// # use bpaf::*;
  /// fn main() -> ExitCode {
  ///   let name = short('n').long("name").argument::<String>("USER");
  ///
  ///   name.to_options().run_with(|user| println!("Hello {user}"))
  /// }
  /// ```
  ///
  /// `program` can be a function too:
  /// ```no_run
  /// # use std::path::PathBuf;
  /// # use std::process::ExitCode;
  /// #
  /// # use bpaf::*;
  /// fn remove(file: PathBuf) -> std::io::Result<()> {
  ///   std::fs::remove_file(file)
  /// }
  ///
  /// fn main() -> ExitCode {
  ///   positional::<PathBuf>("FILE").to_options().run_with(remove)
  /// }
  /// ```
  #[must_use = "return the exit code from `main`"]
  pub fn run_with<R: Termination>(self, program: impl FnOnce(T) -> R) -> ExitCode {
    match self.run() {
      Ok(parsed) => program(parsed).report(),
      Err(failure) => failure.exit_code(),
    }
  }

  /// Execute the [`OptionParser`] and produce a values for unit tests or manual processing
  ///
  /// ```rust
  /// # use bpaf::*;
  /// # /*
  /// #[test]
  /// fn positional_argument() {
  /// # */
  ///   let parser = positional::<String>("FILE").help("File to process").to_options();
  ///
  ///   let help = parser.run_inner(&["--help"]).unwrap_err().into_stdout();
  ///   let expected_help = "\
  /// Usage: FILE
  ///
  /// Available positional items:
  ///     FILE        File to process
  ///
  /// Available options:
  ///     -h, --help  Prints help information
  /// ";
  ///   assert_eq!(help.as_deref(), Ok(expected_help));
  /// # /*
  /// }
  /// # */
  /// ```
  ///
  /// See also [`Args`] and it's `From` impls to produce input and [`ParseFailure::into_stderr`]
  /// / [`ParseFailure::into_stdout`] for processing results.
  ///
  /// # Errors
  ///
  /// If parser can't produce desired result `run_inner` returns [`ParseFailure`] which represents
  /// runtime behavior: one branch to print something to stdout and exit with success and the
  /// other branch to print something to stderr and exit with failure.
  ///
  /// `bpaf` generates contents of this `ParseFailure` using expected textual output from
  /// [`parse`](Parser::parse), stdout/stderr isn't actually captured.
  ///
  /// Exact string reperentations may change between versions including minor releases.
  pub fn run_inner<'a>(&self, args: impl Into<Args<'a>>) -> Result<T, ParseFailure>
  where
    Self: Sized,
  {
    // prepare available short flags and arguments for disambiguation
    let mut short_flags = Vec::new();
    let mut short_args = Vec::new();
    self.inner.meta().collect_shorts(&mut short_flags, &mut short_args);
    short_flags.extend(self.info.help_arg.0.shorts());
    short_flags.extend(self.info.version_arg.0.shorts());

    let (mut state, interruption) = State::construct(args.into(), &short_flags, &short_args);
    match interruption {
      #[cfg(feature = "autocomplete")]
      Some(Interruption::Script(script)) => Err(ParseFailure::Completion(script)),
      // completion works with incomplete input
      #[cfg(feature = "autocomplete")]
      Some(Interruption::Ambiguity(_)) if state.comp_ref().is_some() => self.run_subparser(&mut state),
      Some(Interruption::Ambiguity(ambiguity)) => Err(Message::Ambiguity(ambiguity).render(&state, &self.inner.meta())),
      None => self.run_subparser(&mut state),
    }
  }

  /// Run subparser, implementation detail
  pub(super) fn run_subparser(&self, args: &mut State) -> Result<T, ParseFailure> {
    // process should work like this:
    // - inner parser is evaluated, it returns Error
    // - if error is finalized (ParseFailure) - it is simply propagated outwards, otherwise we are
    //   making a few attempts at improving it after dealing with autocomplete/help
    //
    // - generate autocomplete, if enabled
    // - produce --help, --version
    // - Try to improve error message and finalize it otherwise
    //
    // outer parser gets value in ParseFailure format

    let no_args = args.is_empty();
    let outcome = self.inner.eval(args);

    // Don't override inner parser printing usage info
    let parser_failed = !matches!(outcome, Ok(_) | Err(Error(Message::ParseFailure(ParseFailure::Stdout(..)))));
    if parser_failed && self.info.help_if_no_args && no_args {
      return Err(ParseFailure::Stdout(self.render_help(args)?, false));
    }

    if let Err(Error(Message::ParseFailure(failure))) = outcome {
      return Err(failure);
    }
    #[cfg(feature = "autocomplete")]
    if let Some(completion) = check_complete(args) {
      return Err(completion);
    }

    let message = match outcome {
      Ok(parsed) => {
        let Some((ix, _)) = args.items_iter().next() else {
          return Ok(parsed);
        };
        Message::Unconsumed(ix)
      }
      Err(Error(message)) => message,
    };

    // handle --help and --version messages
    match self.info.extra_params(args) {
      Some(ExtraParams::Help(detailed)) => Err(ParseFailure::Stdout(self.render_help(args)?, detailed)),
      Some(ExtraParams::Version(version)) => {
        let mut doc = Doc::default();
        doc.block(Block::Paragraph, |block| {
          block.text("Version: ");
          block.doc(&version);
        });
        Err(ParseFailure::Stdout(doc, false))
      }
      None => Err(message.render(args, &self.inner.meta())),
    }
  }

  /// Make a help message
  fn render_help(&self, args: &State) -> Result<Doc, InvariantViolation> {
    render_help(&args.path, &self.info, &self.inner.meta(), true)
  }

  /// Get first line of description if Available
  ///
  /// Used internally to avoid duplicating description for [`command`](OptionParser::command).
  pub(super) fn short_descr(&self) -> Option<Doc> {
    self.info.descr.as_ref().and_then(Doc::first_line)
  }

  /// Parse a subcommand
  ///
  /// Subcommands allow to use a totally independent parser inside a current one. Inner parser
  /// can have its own help message, description, version and so on. You can nest them arbitrarily
  /// too.
  ///
  /// # Important restriction
  /// When parsing command arguments from command lines you should have parsers for all your named
  /// values before parsers for commands and positional items. In derive API fields parsed as
  /// positional should be at the end of your `struct`/`enum`. Same rule applies to parsers with
  /// positional fields or commands inside: such parsers should go to the end as well.
  ///
  /// Use [`check_invariants`](OptionParser::check_invariants) in your test to ensure correctness.
  ///
  /// For example for non positional `non_pos` and a command `command` parsers
  /// ```rust
  /// # use bpaf::*;
  /// # let non_pos = || short('n').switch();
  /// # let command = || pure(()).to_options().command("POS");
  /// let valid = construct!(non_pos(), command());
  /// let invalid = construct!(command(), non_pos());
  /// ```
  ///
  /// **`bpaf` shows an error about it instead of a help message unless this restriction holds**
  ///
  /// You can attach a single visible short alias and multiple hidden short and long aliases using
  /// [`short`](Cx) and [`long`](Cx) methods.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/command.md"))]
  /// To represent multiple possible commands it is convenient to use enums
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/command_enum.md"))]
  #[must_use]
  pub fn command(self, name: &'static str) -> Cx<Command<T>>
  where
    T: 'static,
  {
    Cx(Command::new(name, self))
  }

  /// Set the version field.
  ///
  /// By default `bpaf` won't include any version info and won't accept `--version` switch.
  ///
  /// # Combinatoric usage
  ///
  /// ```rust
  /// use bpaf::*;
  /// fn options() -> OptionParser<bool> {
  ///   short('s').switch().to_options().version(env!("CARGO_PKG_VERSION"))
  /// }
  /// ```
  ///
  /// # Derive usage
  ///
  /// `version` annotation is available after `options` and `command` annotations, takes an
  /// optional argument - version value to use, otherwise `bpaf_derive` would use value from
  /// cargo.
  ///
  /// ```rust
  /// # use bpaf::*;
  /// #[derive(Debug, Clone, Bpaf)]
  /// #[bpaf(options, version)]
  /// struct Options {
  ///   #[bpaf(short)]
  ///   switch: bool,
  /// }
  /// ```
  ///
  /// # Example
  /// ```console
  /// $ app --version
  /// Version: 0.5.0
  /// ```
  #[must_use]
  pub fn version<B: Into<Doc>>(mut self, version: B) -> Self {
    self.info.version = Some(version.into());
    self
  }

  /// Set the description field
  ///
  /// Description field should be 1-2 lines long briefly explaining program purpose. If
  /// description field is present `bpaf` would print it right before the usage line.
  ///
  /// # Combinatoric usage
  /// ```rust
  /// # use bpaf::*;
  /// fn options() -> OptionParser<bool> {
  ///   short('s')
  ///     .switch()
  ///     .to_options()
  ///     .descr("This is a description")
  ///     .header("This is a header")
  ///     .footer("This is a footer")
  /// }
  /// ```
  ///
  /// # Derive usage
  ///
  /// `bpaf_derive` uses doc comments on the `struct` / `enum` to derive description, it skips
  /// single empty lines and uses double empty lines break it into blocks. `bpaf_derive` would use
  /// first block as the description, second block - header, third block - footer.
  ///
  /// ```rust
  /// # use bpaf::*;
  /// #[derive(Debug, Clone, Bpaf)]
  /// #[bpaf(options, version)]
  /// /// This is a description
  /// ///
  /// ///
  /// /// This is a header
  /// ///
  /// ///
  /// /// This is a footer
  /// ///
  /// ///
  /// /// This is just a comment
  /// struct Options {
  ///   #[bpaf(short)]
  ///   switch: bool,
  /// }
  /// ```
  ///
  /// # Example
  ///
  /// ```console
  /// This is a description
  ///
  /// Usage: [-s]
  ///
  /// This is a header
  ///
  /// Available options:
  ///     -s
  ///     -h, --help     Prints help information
  ///     -V, --version  Prints version information
  ///
  /// This is a footer
  /// ```
  #[must_use]
  pub fn descr<B: Into<Doc>>(mut self, descr: B) -> Self {
    self.info.descr = Some(descr.into());
    self
  }

  /// Set the header field
  ///
  /// `bpaf` displays the header between the usage line and a list of the available options in
  /// `--help` output
  ///
  /// # Combinatoric usage
  /// ```rust
  /// # use bpaf::*;
  /// fn options() -> OptionParser<bool> {
  ///   short('s')
  ///     .switch()
  ///     .to_options()
  ///     .descr("This is a description")
  ///     .header("This is a header")
  ///     .footer("This is a footer")
  /// }
  /// ```
  ///
  /// # Derive usage
  ///
  /// `bpaf_derive` uses doc comments on the `struct` / `enum` to derive description, it skips
  /// single empty lines and uses double empty lines break it into blocks. `bpaf_derive` would use
  /// first block as the description, second block - header, third block - footer.
  ///
  /// ```rust
  /// # use bpaf::*;
  /// #[derive(Debug, Clone, Bpaf)]
  /// #[bpaf(options, version)]
  /// /// This is a description
  /// ///
  /// ///
  /// /// This is a header
  /// ///
  /// ///
  /// /// This is a footer
  /// ///
  /// ///
  /// /// This is just a comment
  /// struct Options {
  ///   #[bpaf(short)]
  ///   switch: bool,
  /// }
  /// ```
  ///
  /// # Example
  ///
  /// ```console
  /// This is a description
  ///
  /// Usage: [-s]
  ///
  /// This is a header
  ///
  /// Available options:
  ///     -s
  ///     -h, --help     Prints help information
  ///     -V, --version  Prints version information
  ///
  /// This is a footer
  /// ```
  #[must_use]
  pub fn header<B: Into<Doc>>(mut self, header: B) -> Self {
    self.info.header = Some(header.into());
    self
  }

  /// Set the footer field
  ///
  /// `bpaf` displays the footer after list of the available options in `--help` output
  ///
  /// # Combinatoric usage
  /// ```rust
  /// # use bpaf::*;
  /// fn options() -> OptionParser<bool> {
  ///   short('s')
  ///     .switch()
  ///     .to_options()
  ///     .descr("This is a description")
  ///     .header("This is a header")
  ///     .footer("This is a footer")
  /// }
  /// ```
  ///
  /// # Derive usage
  ///
  /// `bpaf_derive` uses doc comments on the `struct` / `enum` to derive description, it skips
  /// single empty lines and uses double empty lines break it into blocks. `bpaf_derive` would use
  /// first block as the description, second block - header, third block - footer.
  ///
  /// ```rust
  /// # use bpaf::*;
  /// #[derive(Debug, Clone, Bpaf)]
  /// #[bpaf(options, version)]
  /// /// This is a description
  /// ///
  /// ///
  /// /// This is a header
  /// ///
  /// ///
  /// /// This is a footer
  /// ///
  /// ///
  /// /// This is just a comment
  /// struct Options {
  ///   #[bpaf(short)]
  ///   switch: bool,
  /// }
  /// ```
  ///
  /// # Example
  ///
  /// ```console
  /// This is a description
  ///
  /// Usage: [-s]
  ///
  /// This is a header
  ///
  /// Available options:
  ///     -s
  ///     -h, --help     Prints help information
  ///     -V, --version  Prints version information
  ///
  /// This is a footer
  /// ```
  #[must_use]
  pub fn footer<M: Into<Doc>>(mut self, footer: M) -> Self {
    self.info.footer = Some(footer.into());
    self
  }

  /// Set custom usage field
  ///
  /// Custom usage field to use instead of one derived by `bpaf`.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/usage.md"))]
  #[must_use]
  pub fn usage<B>(mut self, usage: B) -> Self
  where
    B: Into<Doc>,
  {
    self.info.usage = Some(usage.into());
    self
  }

  /// Generate new usage line using automatically derived usage
  ///
  /// You can customize the surroundings of the usage line while still having part that frequently
  /// changes generated by bpaf
  ///
  /// At the moment this method is not directly supported by derive API, but since it gives you an
  /// object of [`OptionParser<T>`](OptionParser) type you can alter it using Combinatoric API:
  /// ```text
  /// #[derive(Debug, Clone, Bpaf)]
  /// pub struct Options {
  ///     ...
  /// }
  ///
  /// fn my_decor(usage: Doc) -> Doc {
  ///     ...
  /// }
  ///
  /// fn main() -> ExitCode {
  ///     options().with_usage(my_decor).run_with(|options| {
  ///         ...
  ///     })
  /// }
  /// ```
  #[must_use]
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/with_usage.md"))]
  pub fn with_usage<F>(mut self, f: F) -> Self
  where
    F: Fn(Doc) -> Doc,
  {
    let mut usage = Doc::default();
    usage.write_meta(&self.inner.meta(), true);
    self.info.usage = Some(f(usage));
    self
  }

  /// Check the invariants `bpaf` relies on for normal operations
  ///
  /// Best used as part of your test suite:
  /// ```no_run
  /// # use bpaf::*;
  /// #[test]
  /// fn check_options() -> Result<(), InvariantViolation> {
  /// # let options = || short('p').switch().to_options();
  ///   options().check_invariants()
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// Fails if a named item follows a positional item or a command, see
  /// [`positional`](crate::positional) for details
  pub fn check_invariants(&self) -> Result<(), InvariantViolation> {
    InvariantViolation::check(&self.inner.meta())
  }

  /// Customize parser for `--help`
  ///
  /// By default `bpaf` displays help when program is called with either `--help` or `-h`, you
  /// can customize those names and description in the help message
  ///
  /// Note, `--help` is something user expects to work
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/custom_help_version.md"))]
  #[must_use]
  pub fn help_parser(mut self, parser: Cx<Named>) -> Self {
    self.info.help_arg = parser;
    self
  }

  /// Customize parser for `--version`
  ///
  /// By default `bpaf` displays version information when program is called with either `--version`
  /// or `-V` (and version is available), you can customize those names and description in the help
  /// message
  ///
  /// Note, `--version` is something user expects to work
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/custom_help_version.md"))]
  #[must_use]
  pub fn version_parser(mut self, parser: Cx<Named>) -> Self {
    self.info.version_arg = parser;
    self
  }

  /// Print help if app was called with no parameters
  ///
  /// By default `bpaf` tries to parse command line options and displays the best possible error
  /// it can come up with. If application requires a subcommand or some argument and user
  /// specified none - it might be a better experience for user to print the help message.
  ///
  /// ```no_run
  /// # use std::process::ExitCode;
  /// # use bpaf::*;
  /// # fn options() -> OptionParser<bool> { short('a').switch().to_options() }
  /// fn main() -> ExitCode {
  ///   // create option parser in a usual way, derive or combinatoric API
  ///   options().fallback_to_usage().run_with(|opts| println!("{opts:?}"))
  /// }
  /// ```
  ///
  /// For derive macro you can specify `fallback_to_usage` in top level annotations for options
  /// and for individual commands if fallback to useage is the desired behavior:
  ///
  ///
  /// ```ignore
  /// #[derive(Debug, Clone, Bpaf)]
  /// enum Commands {
  ///     #[bpaf(command, fallback_to_usage)]
  ///     Action {
  ///         ...
  ///     }
  /// }
  /// ```
  ///
  /// Or
  ///
  /// ```ignore
  /// #[derive(Debug, Clone, Bpaf)]
  /// #[bpaf(options, fallback_to_usage)]
  /// struct Options {
  ///     ...
  /// }
  ///
  /// fn main() -> ExitCode {
  ///     // falls back to usage
  ///     options().run_with(|options| {
  ///         ...
  ///     })
  /// }
  /// ```
  #[must_use]
  pub const fn fallback_to_usage(mut self) -> Self {
    self.info.help_if_no_args = true;
    self
  }

  /// Set the width of the help message printed to the terminal upon failure
  ///
  /// By default, the help message is printed with a width of 100 characters. This method allows
  /// to change where the help message is wrapped.
  ///
  /// Setting the max width too low may negatively affect the readability of the help message.
  /// Also, the alignment padding of broken lines is always applied.
  #[must_use]
  pub const fn max_width(mut self, width: usize) -> Self {
    self.info.max_width = width;
    self
  }

  /// Render command line documentation for the app into html/markdown mix
  #[cfg(feature = "docgen")]
  #[must_use]
  pub fn render_html(&self, app: impl Into<String>) -> String {
    collect_help(app.into(), &self.inner.meta(), &self.info).render_html(true, false)
  }

  /// Render command line documentation for the app into Markdown
  #[cfg(feature = "docgen")]
  #[must_use]
  pub fn render_markdown(&self, app: impl Into<String>) -> String {
    collect_help(app.into(), &self.inner.meta(), &self.info).render_markdown(true)
  }

  /// Render command line documentation for the app into a manpage
  #[cfg(feature = "docgen")]
  #[must_use]
  pub fn render_manpage(
    &self,
    app: impl AsRef<str>,
    section: &Section<'_>,
    last_update_date: Option<&str>,
    vendor: Option<&str>,
    application_title: Option<&str>,
  ) -> String {
    let doc = collect_manpage(app.as_ref(), &self.inner.meta(), &self.info);
    manpage(&doc, &[
      app.as_ref(),
      section.as_str(),
      last_update_date.unwrap_or("-"),
      vendor.unwrap_or("-"),
      application_title.unwrap_or(""),
    ])
  }
}

/// Documentation for the app itself or for one of its commands
#[cfg(feature = "docgen")]
#[derive(Debug, Clone)]
struct DocSection<'a> {
  /// Path name to the command name starting from the application
  path: Vec<String>,
  /// Documentation
  info: &'a Info,
  /// Parser
  meta: &'a Meta,
}

/// Collect the app and all of its commands, including nested ones
#[cfg(feature = "docgen")]
fn extract_sections<'a>(path: Vec<String>, meta: &'a Meta, documentation: &'a Info) -> Vec<DocSection<'a>> {
  let mut available = HelpItems::default();
  available.append_meta(meta);
  let nested = available.items.iter().flat_map(|element| {
    if let HelpItem::Command {
      name,
      meta: inner_meta,
      info: inner_info,
      ..
    } = *element
    {
      let inner_path = path.iter().cloned().chain([name.to_owned()]).collect();
      extract_sections(inner_path, inner_meta, inner_info)
    } else {
      Vec::new()
    }
  });
  let mut sections = nested.collect::<VecDeque<_>>();
  sections.push_front(DocSection {
    path,
    info: documentation,
    meta,
  });
  sections.into()
}

/// Collect help messages for the app and all of its commands
#[cfg(feature = "docgen")]
fn collect_help(app: String, meta: &Meta, documentation: &Info) -> Doc {
  let sections = extract_sections(vec![app], meta, documentation);
  let mut doc = Doc::default();

  if sections.len() > 1 {
    doc.block(Block::Paragraph, |block| {
      block.block(Block::Header, |header| header.text("Command summary"));
    });

    // TODO - this defines forward references to sections which are rendered differently
    // between html and markdown and never used in console...
    for section in &sections {
      let name = section.path.join(" ");
      let anchor = section.path.join("-").to_lowercase().replace(' ', "-");
      doc.block(Block::ItemBody, |body| body.text(&format!("* [`{name}`\u{21b4}](#{anchor})")));
    }
  }

  for section in sections {
    doc.block(Block::Header, |header| header.text(&section.path.join(" ")));
    let help = render_help(&section.path, section.info, section.meta, false);
    doc.doc(&help.unwrap_or_else(|violation| Doc::from(violation.to_string().as_str())));
  }
  doc
}

/// Collect contents of a manpage for the app and all of its commands
#[cfg(feature = "docgen")]
#[allow(
  clippy::single_call_fn,
  reason = "sections of a manpage follow conventions of their own, which have nothing to do with the arguments of the page header"
)]
fn collect_manpage(app: &str, meta: &Meta, documentation: &Info) -> Doc {
  let sections = extract_sections(vec![app.to_owned()], meta, documentation);
  let mut doc = Doc::default();

  if sections.len() > 1 {
    doc.block(Block::Paragraph, |block| {
      block.block(Block::Header, |header| header.text("SYNOPSIS"));
    });
    doc.block(Block::Meta, |block| {
      for section in &sections {
        block.write_path(&section.path);
        block.write_meta(section.meta, true);
        block.text("\n");
      }
    });
  }

  // NAME
  // SYNOPSIS
  // DESCRIPTION
  // EXIT STATUS
  // REPORTING BUGS
  // EXAMPLES
  // SEE ALSO

  for section in &sections {
    if sections.len() > 1 {
      doc.block(Block::Header, |header| header.write_path(&section.path));
    }

    if let Some(ref descr) = section.info.descr {
      doc.block(Block::Header, |header| header.text("NAME"));
      doc.text(app);
      doc.text(" - ");
      doc.doc(descr);
    }

    doc.block(Block::Header, |header| header.text("SYNOPSIS"));
    doc.write_path(&section.path);
    doc.write_meta(section.meta, true);

    if let Some(ref header) = section.info.header {
      doc.block(Block::Paragraph, |block| block.doc(header));
    }

    let help_meta = section.info.help_meta();
    let mut items = HelpItems::default();
    items.append_meta(section.meta);
    items.append_meta(&help_meta);
    write_help_items(&mut doc, items, false);

    if let Some(ref footer) = section.info.footer {
      doc.block(Block::Paragraph, |block| block.doc(footer));
    }
  }
  doc
}
