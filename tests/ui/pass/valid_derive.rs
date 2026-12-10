use bpaf::Bpaf;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
struct Opts {
    /// Number of repetitions
    #[bpaf(short, long, argument("COUNT"))]
    count: usize,
}

fn main() -> Result<(), &'static str> {
    match opts().run_inner(&["--count", "3"]) {
        Ok(Opts { count: 3 }) => Ok(()),
        Ok(_) => Err("derived parser returned an unexpected count"),
        Err(_) => Err("derived parser rejected a valid command line"),
    }
}
