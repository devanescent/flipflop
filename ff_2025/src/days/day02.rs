use std::collections::HashMap;
use itertools::Itertools;
use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	FFResult::Num(calc_max_height(input, linear_height_change))
}

pub fn solve_part2(input: &String) -> FFResult {
	FFResult::Num(calc_max_height(input, consecutive_height_change))
}

pub fn solve_part3(input: &String) -> FFResult {
	let mut cache = HashMap::<usize, i64>::new();
	cache.insert(0, 0);
	cache.insert(1, 1);
	FFResult::Num(calc_max_height(input, |n| fibonacci_height_change(n, &mut cache)))
}

fn calc_max_height<F>(input: &String, mut f: F) -> u64 where F : FnMut(usize) -> i64 {
	let max_height: i64 = input
		.trim()
		.chars()
		.chunk_by(|k| *k)
		.into_iter()
		.map(|(k, chunk)| {
			let total_change = f(chunk.count());
			if k == '^' { total_change } else { -total_change }
		})
		.scan(0i64, |acc, x| { *acc += x; Some(*acc) }) // partial sums
		.max()
		.unwrap();

	u64::try_from(max_height).unwrap()
}

fn linear_height_change(n: usize) -> i64 {
	i64::try_from(n).unwrap()
}

fn consecutive_height_change(n: usize) -> i64 {
	i64::try_from(n * (n + 1) / 2).unwrap()
}

fn fibonacci_height_change(n: usize, cache: &mut HashMap::<usize, i64>) -> i64 {
	if n <= 1 {
		i64::try_from(n).unwrap()
	} else {
		let n_1 = n - 1;
		let n_1_val = if cache.contains_key(&n_1) {
			*cache.get(&n_1).unwrap()
		} else {
			let val = fibonacci_height_change(n - 1, cache);
			cache.insert(n_1, val);
			val
		};

		let n_2 = n - 2;
		let n_2_val = cache.get(&n_2).unwrap();

		i64::try_from(n_1_val + n_2_val).unwrap()
	}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("^v^v^v^v^v");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1);
    }

	 #[test]
	fn part1_example2() {
		let input = String::from("^^^v^^^^vvvvvvv");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 6);
    }

	#[test]
    fn part2_example1() {
		let input = String::from("^^^^^");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 15);
    }

	#[test]
    fn part2_example2() {
		let input = String::from("^^^v^^^^vvvvvvv");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 15);
    }

	#[test]
    fn part3_example1() {
		let input = String::from("^^^^^");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 5);
    }

	#[test]
    fn part3_example2() {
		let input = String::from("^^^v^^^^vvvvvvv");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 4);
    }
}
