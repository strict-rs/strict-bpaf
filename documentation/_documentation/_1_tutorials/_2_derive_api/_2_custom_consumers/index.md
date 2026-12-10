#### Customizing the consumers

By default, `bpaf` picks parsers depending on a field type according to those rules:

1. `bool` fields are converted into switches: [`switch`](crate::Cx::switch)
2. `()` (unit) fields, unit variants of an enum or unit structs themselves are handled as
   [`req_flag`](crate::Cx::req_flag) and thus users must always specify them for the parser to
   succeed
3. All other types with no `Vec`/`Option` are parsed using [`FromStr`](std::str::FromStr), but
   smartly, so non-utf8 `PathBuf`/`OsString` are working as expected.
4. For values wrapped in `Option` or `Vec` bpaf derives the inner parser and then applies
   applies logic from [`Parser::optional`] and [`Parser::many`] respectively.

You can change it with annotations like `switch`, `argument` or `positional`


#![cfg_attr(not(doctest), doc = include_str!("docs2/derive_basic_custom_consumer.md"))]

With arguments that consume a value you can specify its type using turbofish-line syntax


```no_run
# use bpaf::*;
use std::process::ExitCode;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
pub struct Options {
    /// A custom argument
    #[bpaf(positional::<usize>("LENGTH"))]
    argument: usize,
}

fn main() -> ExitCode {
    options().run_with(|opts| println!("{opts:?}"))
}
```
