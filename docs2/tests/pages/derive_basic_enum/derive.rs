//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) enum Options {
  File {
    /// Read input from a file
    name: String,
  },

  Url {
    /// Read input from URL
    url:         String,
    /// Authentication method to use for the URL
    auth_method: String,
  },
}
