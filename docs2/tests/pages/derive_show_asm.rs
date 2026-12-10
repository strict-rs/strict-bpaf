#![cfg(test)]
// the page shows shell completion, and only builds with `comptester` can start zsh
#![cfg(feature = "comptester")]

page!(example);
