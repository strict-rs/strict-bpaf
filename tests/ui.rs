//! Compile-diagnostic coverage for `#[derive(Bpaf)]`.
//!
//! Each case directly inside `tests/ui/` is an intentionally-invalid derive; trybuild compares the
//! emitted `compile_error!` (and rustc context) with the sibling `.stderr` file. Cases inside
//! `tests/ui/pass/` must compile and run. Regenerate the snapshots after changing a diagnostic
//! with `TRYBUILD=overwrite cargo test --test ui`.

#[cfg(test)]
mod tests {
  use trybuild::TestCases;
  use trybuild::TryBuildError;

  #[test]
  fn derive_diagnostics() -> Result<(), TryBuildError> {
    let mut cases = TestCases::new();
    cases.pass("tests/ui/pass/*.rs");
    cases.compile_fail("tests/ui/*.rs");
    cases.run()
  }
}
