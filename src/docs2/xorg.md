<details><summary><tt>examples/xorg.rs</tt></summary>

```no_run
//! A way to represent xorg like flags, not a typical usage

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Cx;
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::any;
use bpaf::construct;
use bpaf::parsers::Anything;
use bpaf::positional;
use bpaf::short;

/// Options for the display server
#[derive(Debug, Clone)]
struct Options {
  /// Usual switch
  turbo:      bool,
  /// Screen features
  screen:     Screen,
  /// Extensions to enable or disable
  extensions: Vec<(String, bool)>,
}

/// Screen features
#[derive(Debug, Clone, Copy)]
struct Screen {
  /// Keep contents of hidden windows
  backing:  bool,
  /// Use several monitors as one
  xinerama: bool,
}

/// matches literal name prefixed with - or +
fn toggle_options(meta: &'static str, name: &'static str) -> Cx<Anything<bool>> {
  any(meta, move |word: String| match word.strip_suffix(name)? {
    "+" => Some(true),
    "-" => Some(false),
    _ => None,
  })
  .anywhere()
}

/// Parser for all the options
#[allow(
  clippy::single_call_fn,
  reason = "documentation page about `anywhere` runs this parser with flags in a different order"
)]
fn options() -> OptionParser<Options> {
  let backing = toggle_options("(+|-)backing", "backing")
    .help("Set backing status")
    .fallback(false);
  let xinerama = toggle_options("(+|-)xinerama", "xinerama")
    .help("Set Xinerama status")
    .fallback(true);
  let screen = construct!(Screen {
    backing,
    xinerama
  });
  let turbo = short('t').long("turbo").help("Engage the turbo mode").switch();

  // matches literal +ext and -ext followed by extension name
  let state = toggle_options("(+|-)ext", "ext");
  let name = positional::<String>("EXT").help("Extension to enable or disable, see documentation for the full list");
  let extensions = construct!(state, name)
    .adjacent()
    .map(|(enabled, extension)| (extension, enabled))
    .many();

  construct!(Options {
    turbo,
    screen,
    extensions,
  })
  .to_options()
}

fn main() -> ExitCode {
  options().run_with(|opts| {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "turbo: {}", opts.turbo)?;
    writeln!(stdout, "backing: {}, xinerama: {}", opts.screen.backing, opts.screen.xinerama)?;
    let mut extensions = opts.extensions.into_iter();
    extensions.try_for_each(|(extension, enabled)| writeln!(stdout, "{extension}: {enabled}"))
  })
}

```

</details>

<details><summary>Output</summary>

`xorg` takes parameters in a few different ways, notably as a long name starting with plus or
minus with different defaults


<pre>
$ xorg -xinerama +backing
turbo: false
backing: true, xinerama: false
</pre>


But also as `+ext name` and `-ext name` to enable or disable an extensions


<pre>
$ xorg --turbo +ext banana -ext apple
turbo: true
backing: false, xinerama: true
banana: true
apple: false
</pre>


While `bpaf` takes some effort to render the help even for custom stuff - you can always
bypass it by hiding options and substituting your own with custom `header`/`footer`.


<pre>
$ xorg --help
Usage: xorg [-t] [(+|-)backing] [(+|-)xinerama] [(+|-)ext EXT]...

Available options:
    -t, --turbo    Engage the turbo mode
    (+|-)backing   Set backing status
    (+|-)xinerama  Set Xinerama status
  (+|-)ext EXT
    EXT            Extension to enable or disable, see documentation for the full list

    -h, --help     Prints help information
</pre>

</details>