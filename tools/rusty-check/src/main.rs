use std::process::ExitCode;

fn main() -> ExitCode {
    rusty_check::run(std::env::args_os().skip(1))
}
