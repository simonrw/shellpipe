use std::fs::OpenOptions;
use std::io::{self, Read, Write};

use clap::Parser;

#[derive(Parser)]
/// Safely pipe commands inspecting their contents
struct Args {}

fn main() {
    let _args = Args::parse();

    // Open TTY
    let tty = OpenOptions::new().read(true).write(true).open("/dev/tty");
    if tty.is_err() {
        eprintln!("no TTY available; refusing to continue");
        std::process::exit(3);
    }
    let mut tty = tty.unwrap();

    // Read stdin
    let mut data = Vec::new();
    if let Err(e) = io::stdin().read_to_end(&mut data) {
        eprintln!("error reading stdin: {e}");
        std::process::exit(2);
    }

    // Preview to stderr
    eprintln!("----- BEGIN SCRIPT PREVIEW -----");
    let _ = std::io::stderr().write_all(&data);
    if !data.ends_with(b"\n") {
        let _ = std::io::stderr().write_all(b"\n");
    }
    eprintln!("----- END SCRIPT PREVIEW -----");

    // Prompt
    let _ = tty.write_all(b"Proceed to execute the above via bash? [y/N]: ");
    let mut line = String::new();
    // Read via TTY explicitly
    use std::io::BufRead;
    let mut br = io::BufReader::new(tty);
    let _ = br.read_line(&mut line);

    let yes = matches!(line.trim(), "y" | "Y" | "yes" | "YES");
    if !yes {
        eprintln!("Aborted.");
        std::process::exit(1);
    }

    // Emit to stdout
    if let Err(e) = io::stdout().write_all(&data) {
        eprintln!("error writing output: {e}");
        std::process::exit(4);
    }
}
