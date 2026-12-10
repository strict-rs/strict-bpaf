//! You can construct parser at runtime without having a concrete type too

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::pure;

/// Value with a type known only at runtime
#[derive(Debug, Clone)]
enum Value {
  /// Comes from a switch
  Bool(bool),
  /// Comes from an argument
  Number(usize),
  /// Comes from an argument as is
  String(String),
}

/// Type of a value
#[derive(Debug, Clone, Copy)]
enum Ty {
  /// Switch
  Bool,
  /// Argument with a number
  Number,
  /// Argument with any text
  String,
}

/// Make a parser for a value of a given type
#[allow(
  clippy::single_call_fn,
  reason = "every type of a value needs its own parser, `main` only combines the results"
)]
fn typed(name: &'static str, ty: Ty) -> Box<dyn Parser<(&'static str, Value)>> {
  match ty {
    Ty::Bool => long(name).switch().map(move |enabled| (name, Value::Bool(enabled))).boxed(),
    Ty::Number => long(name)
      .argument::<usize>("NUM")
      .map(move |number| (name, Value::Number(number)))
      .boxed(),
    Ty::String => long(name)
      .help("this can use a help message")
      .argument::<String>("NUM")
      .map(move |text| (name, Value::String(text)))
      .boxed(),
  }
}

fn main() -> ExitCode {
  let fields = [("banana", Ty::Bool), ("width", Ty::Number), ("name", Ty::String)];

  let mut parser = pure(Vec::new()).boxed();
  for (name, ty) in fields {
    let next = typed(name, ty);
    parser = construct!(parser, next)
      .map(|(mut parsed, field)| {
        parsed.push(field);
        parsed
      })
      .boxed();
  }

  parser.to_options().run_with(|options| {
    options.into_iter().try_for_each(|(name, typed_value)| match typed_value {
      Value::Bool(enabled) => writeln!(io::stdout(), "{name}: bool={enabled}"),
      Value::Number(number) => writeln!(io::stdout(), "{name}: number={number}"),
      Value::String(text) => writeln!(io::stdout(), "{name}: string={text}"),
    })
  })
}
