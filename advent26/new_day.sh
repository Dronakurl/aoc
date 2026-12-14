#!/usr/bin/env bash
# Creates a new day: day<N>/day<N>.rs plus input.txt and input_example.txt,
# and registers the binary in Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")"

if [ $# -ne 1 ]; then
    echo "Usage: $0 <day number, e.g. 3>" >&2
    exit 1
fi

N="$1"
DIR="day$N"
BIN="$DIR/day$N.rs"

if [ -e "$DIR" ] || grep -q "\"$BIN\"" Cargo.toml; then
    echo "day$N already exists" >&2
    exit 1
fi

mkdir -p "$DIR"

cat > "$BIN" <<EOF
use common::read_numbers_from_file;
use clap::Parser;
use std::process::exit;

#[derive(Parser)]
#[command(about = "text file")]
struct Args {
    /// Path to the input file
    #[arg(default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/day$N/input_example.txt"))]
    filename: String,
}

fn main() {
    let args = Args::parse();
    let numbers = match read_numbers_from_file(&args.filename) {
        Ok(numbers) => {
            println!(
                "Read {} numbers from file {}",
                numbers.len(),
                &args.filename
            );
            numbers
        }
        Err(e) => {
            eprintln!("Could not read {e} {}", args.filename);
            exit(2);
        }
    };

    // --- your solution here ---
    println!("solution 1 {}", numbers.len());
    println!("solution 2 {}", numbers.len());
}
EOF

touch "$DIR/input.txt" "$DIR/input_example.txt"

# Register the binary in Cargo.toml, before the [dependencies] section
awk -v block="\n[[bin]]\nname = \"day$N\"\npath = \"$BIN\"\n" '
    /^\[dependencies\]/ && !done { print block; done=1 }
    { print }
' Cargo.toml > Cargo.toml.tmp && mv Cargo.toml.tmp Cargo.toml

echo "Created day$N and registered it in Cargo.toml."
echo "Run it with:  cargo run --bin day$N -- input.txt"
