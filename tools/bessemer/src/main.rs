use std::process::ExitCode;

fn main() -> ExitCode {
    bessemer::run(std::env::args_os().skip(1))
}
