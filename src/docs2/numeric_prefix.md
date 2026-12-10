<details><summary><tt>examples/numeric_prefix.rs</tt></summary>

```no_run
//! You can parse multiple positional elements with earlier being optional as well
//! This example takes two - optional numeric prefix and a command name:
//!
//! ```console
//! $ numeric_prefix 8 work
//! work, 8 times
//!
//! $ numeric_prefix sleep
//! sleep
//! ```
//!
//! Generated usage reflects that:
//! `Usage: numeric_prefix [PREFIX] COMMAND`

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::positional;

/// Command to run
#[derive(Debug, Clone)]
struct Options {
  /// How many times to run it
  prefix:  Option<usize>,
  /// Command name
  command: String,
}

/// Parser for an optional number followed by a command
#[allow(
  clippy::single_call_fn,
  reason = "documentation compares results with and without a number using this parser"
)]
fn options() -> OptionParser<Options> {
  let prefix = positional::<usize>("PREFIX")
    .help("Optional numeric command prefix")
    .optional()
    .catch();
  let command = positional::<String>("COMMAND").help("Required command name");

  construct!(Options {
    prefix,
    command
  })
  .to_options()
}

fn main() -> ExitCode {
  options().run_with(|opts| match opts.prefix {
    Some(times) => writeln!(io::stdout(), "{}, {times} times", opts.command),
    None => writeln!(io::stdout(), "{}", opts.command),
  })
}

```

</details>

<details><summary>Output</summary>

If `bpaf` can parse first positional argument as number - it becomes a numeric prefix


<pre>
$ numeric_prefix 10 eat
eat, 10 times
</pre>


Otherwise it gets ignored


<pre>
$ numeric_prefix "just eat"
just eat
</pre>



If validation passes but second argument is missing - in this example there's no fallback


<pre>
$ numeric_prefix 10
Error: expected `COMMAND`, pass `--help` for usage information
</pre>


Help should show that the prefix is optional


<pre>
$ numeric_prefix --help
Usage: numeric_prefix [PREFIX] COMMAND

Available positional items:
    PREFIX      Optional numeric command prefix
    COMMAND     Required command name

Available options:
    -h, --help  Prints help information
</pre>

</details>