#![cfg(test)]

mod combine;
mod derive;

page!(both);

/// Page for the tutorial about the combinatoric API.
mod compose_basic_construct {
  page!(combine of super, "compose_basic_construct.md", Shown);
}
