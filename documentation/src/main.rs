//! Generates `src/_documentation.rs` from `documentation/_documentation`

use std::path::Path;

use documentation::DocumentationError;
use documentation::Section;
use documentation::write_updated;

fn main() -> Result<(), DocumentationError> {
  let package = Path::new(env!("CARGO_MANIFEST_DIR"));
  let root = Section::read(&package.join("_documentation"))?;
  write_updated(&root.render(), &package.join("../src/_documentation.rs"))
}
