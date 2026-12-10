//! Completion of the `derive_show_asm` example.

use comptester::bash_comptest;
use comptester::fish_comptest;
use comptester::zsh_comptest;

use crate::ScreenCheck;
use crate::ensure_screen;

/// Options that take a path or a package
const LOCATION: &str = "\
--manifest-path=PATH     -- Path to Cargo.toml
--target-dir=DIR         -- Custom target directory for generated artifacts
--package=SPEC           -- Package to use if ambigous";

/// Switches for cargo
const CARGO: &str = "\
--dry                    -- Produce a build plan instead of actually building
--frozen                 -- Requires Cargo.lock and cache are up to date
--locked                 -- Requires Cargo.lock is up to date
--offline                -- Run without accessing the network";

/// Group that selects an artifact
const ARTIFACT: &str = "\
Select artifact to use for analysis
--lib                    -- Show results from library code
--test=TEST              -- Show results from a test
--bench=BENCH            -- Show results from a benchmark
--example=EXAMPLE        -- Show results from an example
--bin=BIN                -- Show results from a binary";

/// Groups that configure the output
const OUTPUT: &str = "\
How to render output
--rust                   -- Print interleaved Rust code
--color                  -- Enable color highlighting
--no-color               -- Disable color highlighting
--full-name              -- include full demangled name instead of just prefix
Pick output type
--intel                  -- Generate assembly using Intel style
--att                    -- Generate assembly using AT&T style
Item to pick from the output
FUNCTION: Complete or partial function name to filter";

#[test]
fn all_options_zsh() -> ScreenCheck {
  ensure_screen(
    zsh_comptest("derive_show_asm \t"),
    &format!("% derive_show_asm\n{LOCATION}\n{CARGO}\n{ARTIFACT}\n{OUTPUT}"),
  )
}

#[test]
fn all_options_fish() -> ScreenCheck {
  ensure_screen(
    fish_comptest("derive_show_asm -\t"),
    "% derive_show_asm --
--att            (Generate assembly using AT&T style)
--bench          (Show results from a benchmark)
--bin            (Show results from a binary)
--color          (Enable color highlighting)
--dry            (Produce a build plan instead of actually building)
--example        (Show results from an example)
--frozen         (Requires Cargo.lock and cache are up to date)
--full-name      (include full demangled name instead of just prefix)
--intel          (Generate assembly using Intel style)
--lib            (Show results from library code)
--locked         (Requires Cargo.lock is up to date)
--manifest-path  (Path to Cargo.toml)
--no-color       (Disable color highlighting)
--offline        (Run without accessing the network)
--package        (Package to use if ambigous)
--rust           (Print interleaved Rust code)
--target-dir     (Custom target directory for generated artifacts)
--test           (Show results from a test)",
  )
}

#[test]
fn single_result_zsh() -> ScreenCheck {
  ensure_screen(zsh_comptest("derive_show_asm --li\t"), "% derive_show_asm --lib")
}

#[test]
fn single_result_fish() -> ScreenCheck {
  ensure_screen(fish_comptest("derive_show_asm --li\t"), "% derive_show_asm --lib")
}

#[test]
fn zsh_file_completion() -> ScreenCheck {
  ensure_screen(
    zsh_comptest("derive_show_asm --manifest-path \t"),
    "% derive_show_asm --manifest-path\nCargo.toml  src/        tests/",
  )?;
  ensure_screen(
    zsh_comptest("derive_show_asm --manifest-path C\t"),
    "% derive_show_asm --manifest-path Cargo.toml",
  )
}

#[test]
fn zsh_example_single() -> ScreenCheck {
  ensure_screen(
    zsh_comptest("derive_show_asm --example de\t"),
    "% derive_show_asm --example derive_show_asm",
  )
}

#[test]
fn fish_example_single() -> ScreenCheck {
  ensure_screen(
    fish_comptest("derive_show_asm --example de\t"),
    "% derive_show_asm --example derive_show_asm",
  )
}

#[test]
fn zsh_example_variants() -> ScreenCheck {
  ensure_screen(
    zsh_comptest("derive_show_asm --example co\t"),
    "% derive_show_asm --example co
Select artifact to use for analysis
coreutils
comonad",
  )?;
  ensure_screen(
    zsh_comptest("derive_show_asm --example core\t"),
    "% derive_show_asm --example coreutils",
  )
}

#[test]
fn fish_example_variants() -> ScreenCheck {
  ensure_screen(
    fish_comptest("derive_show_asm --example co\t"),
    "% derive_show_asm --example co\ncomonad  coreutils",
  )?;
  ensure_screen(
    fish_comptest("derive_show_asm --example core\t"),
    "% derive_show_asm --example coreutils",
  )
}

#[test]
fn single_result_bash() -> ScreenCheck {
  ensure_screen(bash_comptest("derive_show_asm --li\t"), "% derive_show_asm --lib")
}

#[test]
fn all_options_bash() -> ScreenCheck {
  ensure_screen(
    bash_comptest("derive_show_asm \t\t"),
    &format!("%\n{LOCATION}\n{ARTIFACT}\n{CARGO}\n{OUTPUT}"),
  )
}

#[test]
fn bash_file_completion() -> ScreenCheck {
  ensure_screen(
    bash_comptest("derive_show_asm --manifest-path \t\t"),
    "%\nCargo.toml  src/        tests/",
  )?;
  // a partial file argument with a unique match completes inline to that file
  ensure_screen(
    bash_comptest("derive_show_asm --manifest-path C\t"),
    "% derive_show_asm --manifest-path Cargo.toml",
  )
}

#[test]
fn bash_example_single() -> ScreenCheck {
  ensure_screen(
    bash_comptest("derive_show_asm --example de\t"),
    "% derive_show_asm --example derive_show_asm",
  )
}

#[test]
fn bash_example_variants() -> ScreenCheck {
  ensure_screen(
    bash_comptest("derive_show_asm --example co\t\t"),
    "%
Select artifact to use for analysis    coreutils
EXAMPLE: Show results from an example  comonad",
  )?;
  ensure_screen(
    bash_comptest("derive_show_asm --example core\t"),
    "% derive_show_asm --example coreutils",
  )
}
