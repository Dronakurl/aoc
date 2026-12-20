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

#[derive(Debug, PartialEq)]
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

struct Robot {
    instructions: Vec<Color>,
    position: usize,
    position_history: Vec<usize>,
    sequence: Vec<Color>,
}

impl Robot {
    fn count_length(&self) -> usize {
        self.position
    }
    fn moveit(&mut self) -> () {
        for instruction in &self.instructions {
            self.position += 1;
            while self.sequence[self.position % 6] != *instruction {
                self.position += 1;
            }
            self.position_history.push(self.position);
        }
    }
    fn movefar(self, c: Color) -> () {
        let x: Vec<(usize, Color)> = self.sequence.into_iter().enumerate().collect();
        self.sequence.
        println!("{x:?}");
        // Ich möchte eine Funktion haben, die Farbe 1,2,3,4,5 nummeriert und dann anhand 
        // 
    }
}

fn main() {
    let args = Args::parse();
    let firstline = read_first_line(&args.filename);
    println!("first line: {firstline:?}");
    let sequence = read_sequence(firstline.unwrap());
    println!("Colors: {:?}", sequence);
    let mut r = Robot {
        // instructions: read_sequence("roygbv".to_string()),
        instructions: sequence,
        position: 0,
        position_history: Vec::new(),
        sequence: read_sequence("roygbv".to_string()),
    };
    r.moveit();
    println!("length: {}", r.count_length());
    r.movefar(Color::Red);
}
