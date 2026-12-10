//! Completion of the `coreutils` example.

use comptester::bash_comptest;
use comptester::elvish_comptest;
use comptester::fish_comptest;
use comptester::zsh_comptest;

use crate::ScreenCheck;
use crate::ensure_screen;

#[test]
fn all_options_zsh() -> ScreenCheck {
  ensure_screen(
    zsh_comptest("coreutils \t"),
    "% coreutils
arch                     -- Print machine architecture.
b2sum                    -- Print or check BLAKE2 (512-bit) checksums.
base32                   -- Base32 encode or decode FILE, or standard input, to standard output.
basename
cat",
  )
}

#[test]
fn all_options_bash() -> ScreenCheck {
  ensure_screen(
    bash_comptest("coreutils \t\t"),
    "%
arch                     -- Print machine architecture.
b2sum                    -- Print or check BLAKE2 (512-bit) checksums.
base32                   -- Base32 encode or decode FILE, or standard input, to standard output.
basename
cat",
  )
}

#[test]
fn all_options_fish() -> ScreenCheck {
  ensure_screen(
    fish_comptest("coreutils \t"),
    "% coreutils
arch    (Print machine architecture.)                                           basename
b2sum   (Print or check BLAKE2 (512-bit) checksums.)                            cat
base32  (Base32 encode or decode FILE, or standard input, to standard output.)",
  )
}

#[test]
fn all_options_elvish() -> ScreenCheck {
  ensure_screen(
    elvish_comptest("coreutils \t"),
    "% coreutils arch
 COMPLETING argument
arch                Print machine architecture.
b2sum               Print or check BLAKE2 (512-bit) checksums.
base32              Base32 encode or decode FILE, or standard input, to standard output.
basename
cat",
  )
}

#[test]
fn cat_zsh() -> ScreenCheck {
  ensure_screen(zsh_comptest("coreutils cat -- \t"), "% coreutils cat --\n      FILE")
}

#[test]
fn cat_fish() -> ScreenCheck {
  ensure_screen(
    fish_comptest("coreutils cat -- \t"),
    "% coreutils cat --\nAGENTS.md  build.rs  Cargo.toml  src/  tests/",
  )
}

#[test]
fn cat_bash() -> ScreenCheck {
  ensure_screen(bash_comptest("coreutils cat -- \t\t"), "%\nFILE")
}
