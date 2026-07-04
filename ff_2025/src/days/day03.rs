use std::collections::HashMap;
use itertools::Itertools;
use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let freqs = input
		.lines()
		.fold(HashMap::<&str, usize>::new(), |mut acc, x| {
			acc.entry(x).and_modify(|e| { *e += 1; }).or_insert(1);
			acc
		} );

	let max_freq = freqs
		.into_iter()
		.max_by(|e1, e2| e1.1.cmp(&e2.1))
		.unwrap();

	FFResult::Str(String::from(max_freq.0))
}

pub fn solve_part2(input: &String) -> FFResult {
	let green_count = input
		.lines()
		.map(|l| BushColor::from(l))
		.filter(|c| c == &BushColor::Green)
		.count();

	FFResult::Num(u64::try_from(green_count).unwrap())
}

pub fn solve_part3(input: &String) -> FFResult {
	let total_price: u64 = input
		.lines()
		.map(|l| BushColor::from(l))
		.map(|c| match c {
			BushColor::Red => 5,
			BushColor::Green => 2,
			BushColor::Blue => 4,
			BushColor::Special => 10
		})
		.sum();

	FFResult::Num(total_price)
}

#[derive(PartialEq)]
enum BushColor {
	Red,
	Green,
	Blue,
	Special
}

impl From<&str> for BushColor {
    fn from(s: &str) -> Self {
        s.split(',').next_tuple().map(|(r,g,b)| {
			if r == g || g == b || b == r {
				BushColor::Special
			} else if r > g && r > b {
				BushColor::Red
			} else if g > r && g > b {
				BushColor::Green
			} else {
				BushColor::Blue
			}
		}).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("10,20,30\r\n20,10,30\r\n30,20,10\r\n10,50,10\r\n50,10,50\r\n10,20,30");
        let result = solve_part1(&input);
        assert_eq!(String::from(result), "10,20,30");
    }

	#[test]
    fn part2_example1() {
		let input = String::from("10,20,30\r\n20,10,30\r\n30,20,10\r\n10,50,10\r\n50,10,50\r\n10,20,30");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 0);
    }

	#[test]
    fn part3_example1() {
		let input = String::from("10,20,30\r\n20,10,30\r\n30,20,10\r\n10,50,10\r\n50,10,50\r\n10,20,30");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 37);
    }
}