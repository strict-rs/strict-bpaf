### Cargo features

* `derive`: adds a dependency on `bpaf_derive` crate and reexport `Bpaf` derive macro. You
  need to enable it to use derive API. Disabled by default.

* `batteries`: helpers implemented with public `bpaf` API. Disabled by default.

* `autocomplete`: enables support for shell autocompletion. Disabled by default.

* `bright-color`, `dull-color`: use more colors when printing `--help` and such. Enabling
  either color feature adds some extra dependencies and might raise MRSV. If you are planning
  to use this feature in a published app - it’s best to expose them as feature flags:
  
  ```toml
  [features]
  bright-color = ["bpaf/bright-color"]
  dull-color = ["bpaf/dull-color"]
  ```
  
  Disabled by default.

* `docgen`: generate documentation from help declaration, see [`OptionParser::render_markdown`][__link72] and [`doc`][__link73]. Disabled by default.


 [__cargo_doc2readme_dependencies_info]: ggGmYW0CYXZlMC43LjJhdIQb2o_SNWoR6AAb3_T-k0ODPHwbnQW7uS_D2XsbjVFFtK-lC3BhYvVhcoQbcQvAQGULdaobIleu3R83LfIbDG8Lr0Lfz8sbqdEydbzzJmphZIKCbl9kb2N1bWVudGF0aW9u9oJkYnBhZmYwLjEwLjA
 [__link0]: https://docs.rs/_documentation/latest/_documentation/?search=_0_intro
 [__link1]: https://docs.rs/_documentation/latest/_documentation/?search=_1_tutorials
 [__link10]: https://docs.rs/bpaf/0.10.0/bpaf/fn.long.html
 [__link11]: crate::env()
 [__link12]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link13]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx::switch
 [__link14]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx::flag
 [__link15]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx::req_flag
 [__link16]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx::argument
 [__link17]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link18]: https://docs.rs/bpaf/0.10.0/bpaf/fn.positional.html
 [__link19]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx::strict
 [__link2]: https://docs.rs/_documentation/latest/_documentation/?search=_1_tutorials::_0_types_of_arguments
 [__link20]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::command
 [__link21]: https://docs.rs/bpaf/0.10.0/bpaf/fn.any.html
 [__link22]: https://docs.rs/bpaf/0.10.0/bpaf/fn.literal.html
 [__link23]: https://docs.rs/bpaf/0.10.0/bpaf/fn.pure.html
 [__link24]: https://docs.rs/bpaf/0.10.0/bpaf/fn.pure_with.html
 [__link25]: https://doc.rust-lang.org/stable/std/?search=str::FromStr
 [__link26]: https://docs.rs/bpaf/0.10.0/bpaf/trait.Parser.html
 [__link27]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::fallback
 [__link28]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::fallback_with
 [__link29]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link3]: https://docs.rs/_documentation/latest/_documentation/?search=_1_tutorials::_1_combinatoric_api
 [__link30]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link31]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link32]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::optional
 [__link33]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link34]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::many
 [__link35]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::some
 [__link36]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::collect
 [__link37]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::take
 [__link38]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::at_least
 [__link39]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::in_range
 [__link4]: https://docs.rs/_documentation/latest/_documentation/?search=_1_tutorials::_2_derive_api
 [__link40]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link41]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::map
 [__link42]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::parse
 [__link43]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::guard
 [__link44]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::to_options
 [__link45]: crate::construct!
 [__link46]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link47]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx::start_adjacent
 [__link48]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::hide_usage
 [__link49]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::hide
 [__link5]: https://docs.rs/_documentation/latest/_documentation/?search=_2_howto
 [__link50]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::group_help
 [__link51]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::with_group_help
 [__link52]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::custom_usage
 [__link53]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::usage
 [__link54]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::with_usage
 [__link55]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::complete
 [__link56]: https://docs.rs/bpaf/0.10.0/bpaf/?search=Parser::complete_shell
 [__link57]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::render_markdown
 [__link58]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::render_html
 [__link59]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::render_manpage
 [__link6]: https://docs.rs/_documentation/latest/_documentation/?search=_4_explanation
 [__link60]: https://docs.rs/bpaf/0.10.0/bpaf/doc/index.html
 [__link61]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::run
 [__link62]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::check_invariants
 [__link63]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::run_inner
 [__link64]: https://docs.rs/bpaf/0.10.0/bpaf/?search=args::Args
 [__link65]: https://doc.rust-lang.org/stable/std/convert/trait.From.html
 [__link66]: https://docs.rs/bpaf/0.10.0/bpaf/?search=args::Args::set_comp
 [__link67]: https://docs.rs/bpaf/0.10.0/bpaf/?search=args::Args::set_name
 [__link68]: https://docs.rs/bpaf/0.10.0/bpaf/?search=error::ParseFailure
 [__link69]: https://docs.rs/bpaf/0.10.0/bpaf/?search=error::ParseFailure::exit_code
 [__link7]: https://github.com/pacak/bpaf/discussions
 [__link70]: https://docs.rs/bpaf/0.10.0/bpaf/?search=error::ParseFailure::unwrap_stdout
 [__link71]: https://docs.rs/bpaf/0.10.0/bpaf/?search=error::ParseFailure::unwrap_stderr
 [__link72]: https://docs.rs/bpaf/0.10.0/bpaf/?search=info::OptionParser::render_markdown
 [__link73]: https://docs.rs/bpaf/0.10.0/bpaf/?search=doc
 [__link8]: https://docs.rs/bpaf/0.10.0/bpaf/?search=cx::Cx
 [__link9]: https://docs.rs/bpaf/0.10.0/bpaf/fn.short.html
