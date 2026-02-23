use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "go-linter")]
#[command(version = "1.0")]
#[command(about = "Lints Go source files", long_about = None)]
pub struct Args {
    #[arg(value_name = "FILE")]
    pub file: PathBuf,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
