//! Ways to run a parser and what it hands back to the program.

use std::env;
use std::ffi::OsString;
use std::fmt::Debug;
use std::io;
use std::process::ExitCode;

use bpaf::Args;
use bpaf::Doc;
use bpaf::MessageStream;
use bpaf::OptionParser;
use bpaf::ParseFailure;
use bpaf::Parser;
use bpaf::RunFailure;
use bpaf::any;
use bpaf::choice;
use bpaf::choice_with;
use bpaf::construct;
use bpaf::doc::ColorChoice;
use bpaf::long;
use bpaf::pure;
use bpaf::short;
use strict_test_support::ensure_eq;
use strict_test_support::ensure_that;

use super::ChildFailure;
use super::Message;
use super::check;
use super::parses;
use super::run_child;
use super::stderr;

/// Parser with a required argument
fn number() -> OptionParser<u32> {
  short('n').argument::<u32>("N").to_options()
}

#[test]
fn run_parses_arguments_of_the_process() -> Result<(), impl Debug> {
  let everything = any::<OsString, _, _>("ARG", Some).many().to_options();
  let expected = env::args_os().skip(1).collect::<Vec<_>>();

  ensure_that(everything.run(), "every argument is parsed", |outcome| {
    outcome.as_ref().is_ok_and(|parsed| *parsed == expected)
  })
  .map(drop)
}

#[test]
fn run_prints_the_error_and_returns_it() -> Result<(), impl Debug> {
  // arguments come from the test harness, it can pass names of tests and never passes `-n`
  let outcome = number().run();

  ensure_that(outcome, "error is written to stderr", |observed| {
    observed.as_ref().is_err_and(|failure| {
      matches!(failure.failure, ParseFailure::Stderr(_)) && failure.written.is_ok() && failure.exit_code() == ExitCode::FAILURE
    })
  })
  .map(drop)
}

#[test]
fn run_with_gives_the_value_to_the_program() -> Result<(), impl Debug> {
  let everything = any::<OsString, _, _>("ARG", Some).many().to_options();
  let mut received = None;
  let code = everything.run_with(|args| {
    received = Some(args);
    ExitCode::from(7)
  });

  let expected = env::args_os().skip(1).collect::<Vec<_>>();
  ensure_eq(
    (received, code),
    (Some(expected), ExitCode::from(7)),
    "program gets the arguments and picks the exit code",
  )
  .map(drop)
}

#[test]
fn run_with_accepts_everything_main_can_return() -> Result<(), impl Debug> {
  let parser = || any::<OsString, _, _>("ARG", Some).many().to_options();
  let codes = [
    parser().run_with(drop),
    parser().run_with(|_args| Ok::<(), &str>(())),
    parser().run_with(|_args| Err::<(), &str>("program failed")),
    parser().run_with(|_args| Ok::<ExitCode, &str>(ExitCode::from(7))),
  ];

  let expected = [ExitCode::SUCCESS, ExitCode::SUCCESS, ExitCode::FAILURE, ExitCode::from(7)];
  ensure_eq(codes, expected, "exit code is the same as if main returned the value").map(drop)
}

#[test]
fn run_with_does_not_start_the_program_after_an_error() -> Result<(), impl Debug> {
  // arguments come from the test harness, it can pass names of tests and never passes `-n`
  let mut started = false;
  let code = number().run_with(|_number| started = true);

  ensure_eq((code, started), (ExitCode::FAILURE, false), "parsing error is a failure").map(drop)
}

#[test]
fn run_with_does_not_start_the_program_after_help() -> Result<(), ChildFailure> {
  run_child("outcomes::run_with_help_child", |_request| {})
}

#[test]
#[ignore = "needs arguments from run_with_does_not_start_the_program_after_help"]
fn run_with_help_child() -> Result<(), impl Debug> {
  // child process gets `--nocapture`, the parser takes it as a request for help
  let mut started = false;
  let code = number().help_parser(long("nocapture")).run_with(|_number| started = true);

  ensure_eq((code, started), (ExitCode::SUCCESS, false), "help is a success").map(drop)
}

#[test]
fn exit_code_depends_on_the_message_and_on_writing_it() -> Result<(), impl Debug> {
  let help = || ParseFailure::Stdout(Doc::from("help"), true);
  let completion = || ParseFailure::Completion("completion".to_owned());
  let error = || ParseFailure::Stderr(Doc::from("error"));
  let broken_pipe = || Err(io::Error::from(io::ErrorKind::BrokenPipe));

  let codes = [
    (help(), Ok(())),
    (completion(), Ok(())),
    (error(), Ok(())),
    (help(), broken_pipe()),
    (completion(), broken_pipe()),
    (error(), broken_pipe()),
  ]
  .map(|(failure, written)| {
    ExitCode::from(RunFailure {
      failure,
      written,
    })
  });

  let expected = [
    ExitCode::SUCCESS,
    ExitCode::SUCCESS,
    ExitCode::FAILURE,
    ExitCode::FAILURE,
    ExitCode::FAILURE,
    ExitCode::FAILURE,
  ];
  ensure_eq(codes, expected, "program succeeds only if user can see what they asked for").map(drop)
}

#[test]
fn messages_convert_into_text_of_their_own_stream() -> Result<(), impl Debug> {
  let streams = |args: &[&str]| {
    number()
      .run_inner(args)
      .map_err(|failure| (failure.clone().into_stdout().is_ok(), failure.into_stderr().is_ok()))
  };

  let observed = (streams(&["--help"]), streams(&[]), streams(&["-n", "1"]));
  ensure_eq(
    observed,
    (Err((true, false)), Err((false, true)), Ok(1)),
    "only one of streams has the text",
  )
  .map(drop)
}

#[test]
fn message_for_the_other_stream_is_given_back() -> Result<(), impl Debug> {
  let recovered = |args: &[&str]| {
    number().run_inner(args).map_err(|failure| {
      let returned = failure.into_stdout().and_then(|text| Err(ParseFailure::Completion(text)));
      returned.map_err(Message::from)
    })
  };

  let error = "expected `-n=N`, pass `--help` for usage information";
  let expected: Result<u32, Result<String, Message>> = Err(Err(Message::Stderr(error.to_owned())));
  ensure_eq(recovered(&[]), expected, "parsing error survives `into_stdout`").map(drop)
}

#[test]
fn print_message_reports_the_outcome_of_writing() -> Result<(), impl Debug> {
  let written = number().run_inner(&[]).map_err(|failure| failure.print_message(80).is_ok());
  ensure_eq(written, Err(true), "parsing error is written to stderr").map(drop)
}

#[test]
fn completion_script_is_an_outcome() -> Result<(), impl Debug> {
  let named = Args::from(&["--bpaf-complete-style-elvish"]).set_name("app");
  let script = "set edit:completion:arg-completer[app] = { |@args| var args = $args[1..];
     eval (app --bpaf-complete-rev=11 $@args | slurp) &ns=(ns [&args=$args])
}
";
  check(&number(), named, Err(Message::Completion(script.to_owned())))?;

  // script needs to call the program by its name
  let error = "expected `-n=N`, got `--bpaf-complete-style-elvish`. Pass `--help` for usage information";
  stderr(&number(), &["--bpaf-complete-style-elvish"], error)
}

#[cfg(debug_assertions)]
#[test]
fn unsupported_completion_revision_is_an_error() -> Result<(), impl Debug> {
  stderr(
    &number(),
    &["--bpaf-complete-rev=42", "-"],
    "Unsupported output revision 42, you need to genenerate your shell completion files for the app",
  )
}

#[cfg(not(debug_assertions))]
#[test]
fn unsupported_completion_revision_completes_to_nothing() -> Result<(), impl Debug> {
  check(&number(), &["--bpaf-complete-rev=42", "-"], Err(Message::Completion(String::new())))
}

#[test]
fn adjacent_without_a_required_item_is_an_error() -> Result<(), impl Debug> {
  let first = pure(1);
  let second = pure(2);
  let parser = construct!(first, second).adjacent().to_options();

  stderr(&parser, &[], "bpaf usage BUG: adjacent should start with a required argument")
}

#[test]
fn de_yoda() -> Result<(), impl Debug> {
  let parser = construct!(item_a(short('a').switch()), item_b(short('b').switch())).to_options();

  parses(&parser, &[], (false, false))?;
  parses(&parser, &["-a", "-b"], (true, true))
}

#[test]
fn choice_with_uses_custom_empty_message() -> Result<(), impl Debug> {
  let custom: Vec<Box<dyn Parser<u32>>> = Vec::new();
  stderr(&choice_with(custom, "nothing registered").to_options(), &[], "nothing registered")?;

  // `choice` keeps its original fixed message.
  let original: Vec<Box<dyn Parser<u32>>> = Vec::new();
  stderr(&choice(original).to_options(), &[], "Invalid choice usage")
}

#[test]
fn choice_with_folds_non_empty_parsers() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(1).boxed();
  let item_b = short('b').req_flag(2).boxed();
  let parser = choice_with(vec![item_a, item_b], "unused").to_options();

  parses(&parser, &["-a"], 1)?;
  parses(&parser, &["-b"], 2)
}

#[test]
fn render_message_stderr_failure() -> Result<(), impl Debug> {
  // missing required argument produces a `Stderr` failure
  let rendered = number()
    .run_inner(&[])
    .map_err(|failure| [ColorChoice::Never, ColorChoice::Always, ColorChoice::Auto].map(|color| failure.render_message(color, 80)));

  ensure_that(rendered, "errors go to stderr, styling depends on the choice", |observed| {
    observed.as_ref().is_err_and(|messages| {
      let [ref plain, ref colored, _] = *messages;
      let expected = "Error: expected `-n=N`, pass `--help` for usage information\n";
      let valid = messages
        .iter()
        .all(|message| message.stream == MessageStream::Stderr && message.exit_code == 1 && message.text.ends_with('\n'));
      valid && plain.text == expected && colored.text.contains('\u{1b}')
    })
  })
  .map(drop)
}

#[test]
fn render_message_stdout_help() -> Result<(), impl Debug> {
  // `--help` produces a `Stdout` failure with exit code 0
  let rendered = number()
    .run_inner(&["--help"])
    .map_err(|failure| failure.render_message(ColorChoice::Never, 80));

  ensure_that(rendered, "help goes to stdout without any styling", |observed| {
    observed.as_ref().is_err_and(|message| {
      let plain = message.text.starts_with("Usage: -n=N\n") && !message.text.contains('\u{1b}');
      message.stream == MessageStream::Stdout && message.exit_code == 0 && plain
    })
  })
  .map(drop)
}
