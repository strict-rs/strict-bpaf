### Consuming items - making `Parser`

`bpaf` allows you to describe the parsers using a mix of two APIs: combinatoric and derive.
Both APIs can achieve the same results, you can use one that better suits your needs. You can
find documentation with more examples following those links.

* For an argument with a name you start a [`Cx<Named>`][__link8] builder from a combination of
  [`short`][__link9], [`long`][__link10] and [`env`][__link11]. At the same time you can attach [`help`][__link12].
* [`switch`][__link13] - simple switch that returns `true` if it’s present on a command line
  and `false` otherwise.
* [`flag`][__link14] - a variant of `switch` that lets you return one of two custom values,
  for example `Color::On` and `Color::Off`.
* [`req_flag`][__link15] - a variant of `switch` that only succeeds when its name is
  present on a command line
* [`argument`][__link16] - named argument containing a value, you can further customize
  it with [`adjacent`][__link17]
* [`positional`][__link18] - positional argument, you can further customize it with
  [`strict`][__link19]
* [`OptionParser::command`][__link20] - subcommand parser.
* [`any`][__link21] and its specialized version [`literal`][__link22] are escape hatches that can parse anything
  not fitting into usual classification.
* [`pure`][__link23] and [`pure_with`][__link24] - a way to generate a value that can be composed without parsing
  it from the command line.
