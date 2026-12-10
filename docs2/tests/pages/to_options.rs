#![cfg(test)]

mod combine;
mod derive;

page!(both);

/// Page for the tutorial about the combinatoric API.
mod compose_basic_to_options {
  page!(combine of super, "cases.md", Hidden);
}
