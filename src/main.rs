mod cli;
mod diagnostics;
mod linter;
mod parser;
mod rules;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use cli::Args;
use linter::Linter;

fn collect_go_files(path: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if path.is_file() {
        if path.extension().and_then(|e| e.to_str()) == Some("go") {
            files.push(path.to_path_buf());
        }
    } else if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                files.extend(collect_go_files(&entry.path()));
            }
        }
    }
    files
}

fn main() {
    let args = Args::parse_args();

    if !args.path.exists() {
        eprintln!("error: path `{}` does not exist", args.path.display());
        std::process::exit(1);
    }

    let mut files = collect_go_files(&args.path);
    files.sort();

    if files.is_empty() {
        eprintln!("No .go files found in `{}`", args.path.display());
        return;
    }

    let linter = Linter::new();
    let mut lines: Vec<String> = Vec::new();

    for path in &files {
        let file = path.to_string_lossy().to_string();
        let (tree, source) = parser::parse(file.clone());
        for d in linter.run(&tree, &source, &file) {
            lines.push(format!(
                "{}:{}:{} [{}] {}",
                d.file, d.line, d.column, d.rule, d.message
            ));
        }
    }

    if lines.is_empty() {
        return;
    }

    match args.output {
        Some(out_path) => {
            let content = lines.join("\n") + "\n";
            if let Err(e) = fs::write(&out_path, &content) {
                eprintln!("error: could not write to `{}`: {}", out_path.display(), e);
                std::process::exit(1);
            }
        }
        None => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            for line in &lines {
                writeln!(handle, "{}", line).ok();
            }
        }
    }
}
