#![cfg(test)]

mod combine;
mod derive;

page!(both);

/// Page for the tutorial about the combinatoric API.
mod compose_basic_command {
  page!(combine of super, "cases.md", Hidden);
}
