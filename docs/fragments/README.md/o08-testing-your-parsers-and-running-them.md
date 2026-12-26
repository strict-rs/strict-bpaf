### Run and test a parser

Choose an [`OptionParser` method](src/engine/info.rs) according to who handles output and termination.

| Method | Successful parse | Help, completion, or error |
| --- | --- | --- |
| `run_with` | Call the handler once and return its exit code. | Print the message and return an exit code without calling the handler. |
| `run` | Return `Ok(value)` for the caller to use. | Return [`RunFailure`](src/engine/error.rs) with the parse outcome and the result of writing the message. |
| `run_inner` | Return the value parsed from supplied arguments. | Return `ParseFailure` so the caller can inspect or render it. |

Help and completion normally succeed. A parse error or a failed write produces a failure status. Use `RunFailure::exit_code` to account for both the parse outcome and the write result.

In tests, call `check_invariants` to detect invalid parser structures. Pass a slice directly to `run_inner` or build [`Args`](src/engine/args.rs) with `Args::from`. Set the program name with `set_name` and request completion with `set_comp` when `autocomplete` is enabled. Inspect `ParseFailure` directly or use `exit_code`, `into_stdout`, or `into_stderr`. The [outcome tests](https://github.com/strict-rs/strict-bpaf/blob/strict/tests/integration/outcomes.rs) exercise the exit status, output stream, and message.
