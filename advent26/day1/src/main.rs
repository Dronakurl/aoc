extern crate clap;

use clap::Parser;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::exit;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(about = "text file")]
struct Args {
    /// Path to the input file
    #[arg(default_value = "input_example.txt")]
    filename: String,
}

fn read_numbers_from_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<u64>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let numbers: Vec<u64> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            line.parse::<u64>()
                .map_err(|e| eprintln!("Warning: Could not parse '{line}': {e}"))
                .ok()
        })
        .collect();

    Ok(numbers)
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
            println!("number of numbers: {:?}", numbers.len());
            numbers
        }
        Err(e) => {
            eprintln!("Could not read {e} {}", args.filename);
            exit(2);
        }
    };
    let mut multitudes: HashMap<u64, u64> = HashMap::new();
    numbers.iter().for_each(|number| {
        multitudes
            .entry(*number)
            .and_modify(|x| *x += 1)
            .or_insert(1);
    });
    let mut vec: Vec<(u64, u64)> = multitudes.iter().map(|k| (*k.0, *k.1)).collect();
    vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    // multitudes.iter().max_by(compare)

    // println!("Numbers {numbers:?}");
    // println!("Numbers {multitudes:?}");
    // println!("vec {vec:?}");

    let solution1 = &vec[..3].iter().fold(1, |x, y| x * y.0);
    println!("solution 1 {solution1:?}");
    let xx = &vec[vec.len() - 3..];
    println!("vec {xx:?}");
    let solution2 = &vec[vec.len() - 3..].iter().fold(1, |x, y| x * y.0);
    println!("solution 2 {solution2:?}");
}
