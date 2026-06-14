use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "golint")]
#[command(version = "1.0")]
#[command(about = "Lints Go source files", long_about = None)]
pub struct Args {
    #[arg(value_name = "PATH", help = "Go source file or directory to lint")]
    pub path: PathBuf,

    #[arg(
        short,
        long,
        value_name = "FILE",
        help = "Write diagnostics to FILE instead of stdout"
    )]
    pub output: Option<PathBuf>,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
