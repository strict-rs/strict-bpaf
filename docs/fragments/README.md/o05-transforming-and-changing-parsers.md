### Transform values and handle missing input

Each [`Parser`](src/engine/parser.rs) method acts on the preceding result. A primitive parser can return a `bool`, a `PathBuf`, or a value parsed with [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html). Use [`map`](src/docs2/map.md) for an infallible conversion, [`parse`](src/docs2/parse.md) for a fallible conversion, and [`guard`](src/docs2/guard.md) to validate the result.

For a numeric argument such as `--width 8`, decide what should happen when the user omits the option or supplies an invalid value.

- [`optional`](src/docs2/optional.md) returns `None` for an absent option. `fallback` supplies a default, and `fallback_with` computes one. Show the default in help with [`display_fallback`](src/docs2/dis_fallback.md), [`debug_fallback`](src/docs2/deb_fallback.md), or [`format_fallback`](src/docs2/format_fallback.md).
- An invalid number such as `--width wide` still fails. With [`optional().catch()`](src/docs2/optional_catch.md), a failed conversion restores the input for another parser. A bare `--width` still reports the missing argument.
- [`many`](src/docs2/many.md), [`some`](src/docs2/some.md), and [`collect`](src/docs2/collect.md) gather repeated values. Bound the count with `take`, `at_least`, or `in_range`. [`catch`](src/docs2/many_catch.md) can stop a repetition and restore the failed attempt. The minimum count still applies.

Call [`to_options`](src/docs2/to_options.md) on the finished parser to get an `OptionParser`.
