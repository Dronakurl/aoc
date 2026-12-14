use clap::Parser;
use common::read_first_line;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(about = "text file")]
struct Args {
    /// Path to the input file
    #[arg(default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/day2/input_example.txt"))]
    filename: String,
}

#[derive(Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        match c.to_uppercase().next().unwrap() {
            'R' => Color::Red,
            'O' => Color::Orange,
            'Y' => Color::Yellow,
            'G' => Color::Green,
            'B' => Color::Blue,
            'V' => Color::Violet,
            _ => panic!("Invalid Color"),
        }
    }
}

impl Into<char> for Color {
    fn into(self) -> char {
        match self {
            Color::Red => 'R',
            Color::Orange => 'O',
            Color::Yellow => 'Y',
            Color::Green => 'G',
            Color::Blue => 'B',
            Color::Violet => 'V',
        }
    }
}

fn read_sequence(s: String) -> Vec<Color> {
    println!("Count: {}", s.chars().count());
    s.chars().into_iter().map(Color::from).collect()
}

fn main() {
    let args = Args::parse();
    let firstline = read_first_line(&args.filename);
    println!("first line: {firstline:?}");
    let sequence = read_sequence(firstline.unwrap());
    println!("Colors: {:?}", sequence[0]);
}
