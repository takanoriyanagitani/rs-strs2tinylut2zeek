use std::io;
use std::process::ExitCode;

use rs_strs2tinylut2zeek::SimpleConfig;

fn io_config() -> impl FnOnce() -> Result<SimpleConfig, io::Error> {
    || Ok(SimpleConfig::default())
}

fn io_main() -> impl FnOnce() -> Result<(), io::Error> {
    || {
        let cfg: SimpleConfig = io_config()()?;
        cfg.stdin2lut2zeek2stdout_default()
    }
}

fn sub() -> Result<(), io::Error> {
    io_main()()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
