### Testing your parsers and running them

* You can [`OptionParser::run`][__link61] the parser on the arguments passed on the command line
* [`check_invariants`][__link62] checks for a few invariants in the
  parser `bpaf` relies on
* [`run_inner`][__link63] runs the parser with custom [`Args`][__link64] you can create
  either explicitly or implicitly using one of the [`From`][__link65] implementations, `Args` can be
  customized with [`set_comp`][__link66] and [`set_name`][__link67].
* [`ParseFailure`][__link68] contains the parse outcome, you can consume it either by hands or using one
  of [`exit_code`][__link69], [`unwrap_stdout`][__link70] and
  [`unwrap_stderr`][__link71]
