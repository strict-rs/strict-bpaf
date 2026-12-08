### Transforming and changing parsers

By default primitive parsers gives you back a single `bool`, a single `PathBuf` or a single
value produced by [`FromStr`][__link25] trait, etc. You can further transform it by chaining methods from
[`Parser`][__link26] trait, some of those methods are applied automagically if you are using derive API.

`bpaf` distinguishes two types of parse failures - “value is absent” and “value is present but
invalid”, most parsers listed in this section only handle the first type of failure by default,
but you can use their respective `catch` method to handle the later one.

* [`fallback`][__link27] and [`fallback_with`][__link28] - return a
  different value if parser fails to find what it is looking for. Generated help for former can
  be updated to include default value using [`display_fallback`][__link29], [`debug_fallback`][__link30], or
  [`format_fallback`][__link31].
* [`optional`][__link32] - return `None` if value is missing instead of failing, see
  also [`catch`][__link33].
* [`many`][__link34], [`some`][__link35] and [`collect`][__link36] - collect
  multiple values into a collection, usually a vector; bound the count with
  [`take`][__link37], [`at_least`][__link38] or [`in_range`][__link39], and
  recover from a partially consumed invalid value with [`catch`][__link40].
* [`map`][__link41], [`parse`][__link42] and [`guard`][__link43] - transform
  and/or validate value produced by a parser
* [`to_options`][__link44] - finalize the parser and prepare to run it
