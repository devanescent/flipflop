pub use ff_core::ff_result::FFResult;

pub mod days;
pub use crate::days::*;

pub fn solve(day: u8, part: u8, input: &String) -> FFResult {
    match (day, part) {
		(1, 1) => day01::solve_part1(input),
		_ => panic!("Invalid value for day or part (day: {}, part: {})", day, part)
    }
}