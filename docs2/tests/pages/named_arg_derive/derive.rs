//
use bpaf::Bpaf;
const DB: &str = "DATABASE_VAR";

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Verbosity level
  // No name annotation and name is not a single character:
  // `bpaf` uses it as a long name - `--verbose`
  pub(super) verbose: Option<usize>,

  /// Compile in a release mode
  #[bpaf(short)]
  // Name is long, but explicit annotation for a short name
  // `bpaf` makes a short name from the first symbol: `-r`
  pub(super) release: bool,

  /// Number of parallel jobs, defaults to # of CPUs
  // Explicit annotation with a short name: `-j`
  #[bpaf(short('j'))]
  pub(super) threads: Option<usize>,

  /// Upload artifacts to this storage
  // Explicit annotation for a single suppresses the oher one,
  // but you can specify both of them. `-u` and `--upload`
  #[bpaf(short, long)]
  pub(super) upload: Option<String>,

  /// List of features to activate
  // you can mix explicit annotations with and without names
  // when convenient, here it's `-F` and `--features`
  #[bpaf(short('F'), long)]
  pub(super) features: Vec<String>,

  /// Read information from the database
  #[bpaf(env(DB))]
  // Annotation for `env` does not affect annotation for names
  // so `bpaf` makes `--database` flag too
  pub(super) database: String,

  /// Only print essential information
  #[bpaf(short, long, long("essential"))]
  // `--essential` is a hidden ailias, `-q` and `--quiet` are visible
  pub(super) quiet: bool,

  /// implicit long + env variable "USER"
  #[bpaf(env("USER"))]
  pub(super) user: String,
}
