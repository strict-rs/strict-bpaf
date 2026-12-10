### Testing your parsers and running them

* [`OptionParser::run_with`][__link61] runs the parser on the arguments passed on the command line,
  then your program with the parsed value, and gives you the exit code to return from `main`
* [`OptionParser::run`][__link74] only runs the parser. After printing a help message or an error it
  returns [`RunFailure`][__link75], which knows the exit code
* [`check_invariants`][__link62] checks for a few invariants in the
  parser `bpaf` relies on
* [`run_inner`][__link63] runs the parser with custom [`Args`][__link64] you can create
  either explicitly or implicitly using one of the [`From`][__link65] implementations, `Args` can be
  customized with [`set_comp`][__link66] and [`set_name`][__link67].
* [`ParseFailure`][__link68] contains the parse outcome, you can consume it either by hands or using one
  of [`exit_code`][__link69], [`into_stdout`][__link70] and
  [`into_stderr`][__link71]
