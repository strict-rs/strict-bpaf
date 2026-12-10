//! Assembles a tree of `index.md` files into a tree of rustdoc modules

use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

/// Why the documentation can't be generated
#[derive(Debug, thiserror::Error)]
pub enum DocumentationError {
  /// A file or a directory can't be accessed
  #[error("can't access {}", .path.display())]
  Access {
    /// The file or the directory
    path:   PathBuf,
    /// What went wrong
    source: io::Error,
  },
  /// Directory name is used as a module name and must be valid utf8
  #[error("{} is not a valid module name", .0.display())]
  Name(PathBuf),
  /// First line of every `index.md` is a title
  #[error("{} doesn't start with `#### ` followed by a title", .0.display())]
  Title(PathBuf),
}

/// Turn an error into [`DocumentationError::Access`]
fn access(path: &Path) -> impl FnOnce(io::Error) -> DocumentationError {
  let failed = path.to_owned();
  |source| DocumentationError::Access {
    path: failed,
    source,
  }
}

/// A directory with `index.md`, turns into a module
#[derive(Debug)]
pub struct Section {
  /// Module name
  module:   String,
  /// The first line of `index.md`
  title:    String,
  /// The second line of `index.md`, unless it is blank
  subtitle: Option<String>,
  /// `index.md` as is
  index:    String,
  /// Directories inside, ordered by name
  children: Vec<Self>,
}

/// Sections a page links to: the one above and the ones on each side
#[derive(Debug)]
struct Navigation<'a> {
  /// Section this one is a part of
  parent:   &'a Section,
  /// Section before this one
  previous: Option<&'a Section>,
  /// Section after this one
  next:     Option<&'a Section>,
}

impl Navigation<'_> {
  /// Links for the top and the bottom of a page
  #[allow(
    clippy::single_call_fn,
    reason = "the table with links is the same above and below every page"
  )]
  fn render(&self) -> Vec<String> {
    let link = |text: Option<String>| text.map_or_default(|content| vec![String::new(), content, String::new()]);
    let previous = self
      .previous
      .map(|section| format!("[&larr; {}](super::{})", section.title, section.module));
    let up = format!("[&uarr; {} &uarr;](super::super::{})", self.parent.title, self.parent.module);
    let next = self
      .next
      .map(|section| format!("[{} &rarr;](super::{})", section.title, section.module));

    [
      vec![
        "&nbsp;".to_owned(),
        String::new(),
        "<table width='100%' cellspacing='0' style='border: hidden;'><tr>".to_owned(),
        "  <td style='width: 33%; text-align: left;'>".to_owned(),
      ],
      link(previous),
      vec![
        "  </td>".to_owned(),
        "  <td style='width: 34%; text-align: center;'>".to_owned(),
      ],
      link(Some(up)),
      vec!["  </td>".to_owned(), "  <td style='width: 33%; text-align: right;'>".to_owned()],
      link(next),
      vec!["  </td>".to_owned(), "</tr></table>".to_owned(), String::new()],
    ]
    .concat()
  }
}

impl Section {
  /// Read a directory and everything inside of it
  ///
  /// # Errors
  ///
  /// Fails if something inside is not accessible, not a section or doesn't have a title
  #[allow(
    clippy::single_call_fn,
    reason = "reading the tree is separate from writing the module, so broken sources never change it"
  )]
  pub fn read(path: &Path) -> Result<Self, DocumentationError> {
    let module = path.file_name().and_then(|name| name.to_str());
    let index_path = path.join("index.md");
    let index = fs::read_to_string(&index_path).map_err(access(&index_path))?;
    let mut lines = index.lines();
    let title = lines.next().and_then(|line| line.strip_prefix("#### "));

    let mut paths = Vec::new();
    for entry in fs::read_dir(path).map_err(access(path))? {
      let child = entry.map_err(access(path))?.path();
      if child != index_path {
        paths.push(child);
      }
    }
    paths.sort();

    Ok(Self {
      module: module.ok_or_else(|| DocumentationError::Name(path.to_owned()))?.to_owned(),
      title: title.ok_or(DocumentationError::Title(index_path))?.to_owned(),
      subtitle: lines.next().filter(|line| !line.is_empty()).map(str::to_owned),
      children: paths.iter().map(|child| Self::read(child)).collect::<Result<_, _>>()?,
      index,
    })
  }

  /// Source code of a file with this section as its top level module
  #[must_use]
  pub fn render(&self) -> String {
    let mut lines = self.contents("", &[]);
    lines.extend(self.modules("    "));
    lines.push(String::from("#[cfg(doc)]\nuse crate::*;\n"));
    lines.join("\n")
  }

  /// Documentation of the module itself
  fn contents(&self, padding: &str, around: &[String]) -> Vec<String> {
    let comment = |line: &str| format!("{padding}//! {line}");
    let index = self.index.lines().map(|line| {
      if line.starts_with("#![cfg") {
        format!("{padding}{line}")
      } else {
        comment(line)
      }
    });
    let children = self.children.iter().map(|child| {
      let link = format!("- [{}]({})", child.title, child.module);
      comment(
        &child
          .subtitle
          .iter()
          .fold(link, |text, subtitle| format!("{text} - {subtitle}")),
      )
    });
    let separator = format!("{padding}//!");

    let mut lines = around.iter().map(|line| comment(line)).collect::<Vec<_>>();
    lines.extend(index);
    lines.push(separator.clone());
    lines.extend(children);
    lines.push(separator);
    lines.extend(around.iter().map(|line| comment(line)));
    lines
  }

  /// Modules for the directories inside
  fn modules(&self, padding: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut previous = None;
    let mut remaining = self.children.iter().peekable();
    while let Some(child) = remaining.next() {
      let navigation = Navigation {
        parent: self,
        previous,
        next: remaining.peek().copied(),
      };
      let inner = format!("{padding}    ");
      lines.push(format!("{padding}pub mod {} {{", child.module));
      lines.extend(child.contents(&inner, &navigation.render()));
      lines.extend(child.modules(&inner));
      lines.push(format!("{padding}#[cfg(doc)]\n{padding}use crate::*;\n{padding}}}"));
      previous = Some(child);
    }
    lines
  }
}

/// Replace contents of a file unless it's up to date
///
/// # Errors
///
/// Fails if the file can't be written to
pub fn write_updated(contents: &str, path: &Path) -> Result<(), DocumentationError> {
  let up_to_date = fs::read_to_string(path).is_ok_and(|current| current == contents);
  if up_to_date {
    return Ok(());
  }
  fs::write(path, contents).map_err(access(path))
}
