use std::fs;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg()]
    year: u16,

    #[arg()]
    day: u8,

    #[arg()]
    part: u8,
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("No file 'input.txt' found in project directory");
    let args = Args::parse();

    let res = match args.year {
        2025 => ff_2025::solve(args.day, args.part, &input),
        2026 => ff_2026::solve(args.day, args.part, &input),
           y => panic!("No solutions for year {}", y)
    };
    println!("{}", res);
}
