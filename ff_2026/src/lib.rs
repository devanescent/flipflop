pub use ff_core::ff_result::FFResult;

pub mod days;
pub use crate::days::*;

pub fn solve(day: u8, part: u8, input: &String) -> FFResult {
    match (day, part) {
		(1, 1) => day01::solve_part1(input),
		(1, 2) => day01::solve_part2(input),
		(1, 3) => day01::solve_part3(input),
		(2, 1) => day02::solve_part1(input),
		(2, 2) => day02::solve_part2(input),
		(2, 3) => day02::solve_part3(input),
		(3, 1) => day03::solve_part1(input),
		(3, 2) => day03::solve_part2(input),
		(3, 3) => day03::solve_part3(input),
		(4, 1) => day04::solve_part1(input),
		(4, 2) => day04::solve_part2(input),
		(4, 3) => day04::solve_part3(input),
		(5, 1) => day05::solve_part1(input),
		(5, 2) => day05::solve_part2(input),
		(5, 3) => day05::solve_part3(input),
		(6, 1) => day06::solve_part1(input),
		(6, 2) => day06::solve_part2(input),
		(6, 3) => day06::solve_part3(input),
		(7, 1) => day07::solve_part1(input),
		(7, 2) => day07::solve_part2(input),
		(7, 3) => day07::solve_part3(input),
		(8, 1) => day08::solve_part1(input),
		(8, 2) => day08::solve_part2(input),
		(8, 3) => day08::solve_part3(input),
		(9, 1) => day09::solve_part1(input),
		(9, 2) => day09::solve_part2(input),
		(9, 3) => day09::solve_part3(input),
		(10, 1) => day10::solve_part1(input),
		(10, 2) => day10::solve_part2(input),
		(11, 1) => day11::solve_part1(input),
		(11, 2) => day11::solve_part2(input),
		(11, 3) => day11::solve_part3(input),
		(12, 1) => day12::solve_part1(input),
		(12, 2) => day12::solve_part2(input),
		(12, 3) => day12::solve_part3(input),
		_ => panic!("Invalid value for day or part (day: {}, part: {})", day, part)
    }
}