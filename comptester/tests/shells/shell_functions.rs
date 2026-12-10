//! Values completed by the shell itself: `filenames` asks for files, `raw_completion` for users.

use comptester::bash_comptest;
use comptester::elvish_comptest;
use comptester::fish_comptest;
use comptester::zsh_comptest;

use crate::ScreenCheck;
use crate::ensure_screen;

#[test]
fn raw_code_bash() -> ScreenCheck {
  ensure_screen(bash_comptest("raw_completion --owner roo\t"), "% raw_completion --owner root")
}

#[test]
fn raw_code_zsh() -> ScreenCheck {
  ensure_screen(zsh_comptest("raw_completion --owner roo\t"), "% raw_completion --owner root")
}

#[test]
fn raw_code_fish() -> ScreenCheck {
  ensure_screen(fish_comptest("raw_completion --owner roo\t"), "% raw_completion --owner root")
}

#[test]
fn raw_code_elvish() -> ScreenCheck {
  ensure_screen(elvish_comptest("raw_completion --owner roo\t"), "% raw_completion --owner root")
}

#[test]
fn file_that_fits_the_mask_fish() -> ScreenCheck {
  ensure_screen(fish_comptest("filenames Car\t"), "% filenames Cargo.toml")
}

#[test]
fn file_that_fits_the_mask_elvish() -> ScreenCheck {
  ensure_screen(elvish_comptest("filenames Car\t"), "% filenames Cargo.toml")
}

#[test]
fn file_outside_of_the_mask_fish() -> ScreenCheck {
  ensure_screen(fish_comptest("filenames buil\t"), "% filenames buil")
}

#[test]
fn file_outside_of_the_mask_elvish() -> ScreenCheck {
  ensure_screen(elvish_comptest("filenames buil\t"), "error: no candidates\n% filenames buil")
}

#[test]
fn file_after_a_name_fish() -> ScreenCheck {
  ensure_screen(
    fish_comptest("derive_show_asm --manifest-path=Car\t"),
    "% derive_show_asm --manifest-path=Cargo.toml",
  )
}

#[test]
fn file_after_a_name_elvish() -> ScreenCheck {
  ensure_screen(
    elvish_comptest("derive_show_asm --manifest-path=Car\t"),
    // elvish quotes words with `=` by itself
    "% derive_show_asm '--manifest-path=Cargo.toml'\n COMPLETING argument\nCargo.toml",
  )
}
