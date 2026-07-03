use crate::FFResult;
use itertools::Itertools;

pub fn solve_part1(input: &String) -> FFResult {
	let scores: usize = input
		.lines()
		.map(|l| l.chars()
			.tuples()
			.filter(|(a,b)| a == &'b' && b == &'a' || a == &'n' && (b == &'a' || b == &'e'))
			.count())
		.sum();

	FFResult::Num(u64::try_from(scores).unwrap())
}

pub fn solve_part2(input: &String) -> FFResult {
	let scores: usize = input
		.lines()
		.map(|l| l.chars()
			.tuples()
			.filter(|(a,b)| a == &'b' && b == &'a' || a == &'n' && (b == &'a' || b == &'e'))
			.count())
		.filter(|s| s % 2 == 0) // only score even values
		.sum();

	FFResult::Num(u64::try_from(scores).unwrap())
}

pub fn solve_part3(input: &String) -> FFResult {
	let scores: usize = input
		.lines()
		.filter(|l| !l.contains('e'))
		.map(|l| l.chars()
			.tuples()
			.filter(|(a,b)| a == &'b' && b == &'a' || a == &'n' && (b == &'a' || b == &'e'))
			.count())
		.sum();

	FFResult::Num(u64::try_from(scores).unwrap())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("banana\r\nbanenanana\r\nbananana\r\nbananananana\r\nbananananana");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 24);
    }

	#[test]
    fn part2_example1() {
		let input = String::from("banana\r\nbanenanana\r\nbananana\r\nbananananana\r\nbananananana");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 16);
    }

	#[test]
    fn part3_example1() {
		let input = String::from("banana\r\nbanenanana\r\nbananana\r\nbananananana\r\nbananananana");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 19);
    }
}
