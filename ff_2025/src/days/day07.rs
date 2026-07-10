use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let grids: Vec<Vec<u8>> = get_grid_definions(input)
		.map(|g| vec![g.0, g.1])
		.collect();

	let paths = grids
		.into_iter()
		.map(|g| get_total_path_count(g))
		.sum();

	FFResult::Num(paths)
}

pub fn solve_part2(input: &String) -> FFResult {
	let grids: Vec<Vec<u8>> = get_grid_definions(input)
		.map(|g| vec![g.0, g.1, g.0])
		.collect();

	let paths = grids
		.into_iter()
		.map(|g| get_total_path_count(g))
		.sum();

	FFResult::Num(paths)
}

pub fn solve_part3(input: &String) -> FFResult {
	let grids: Vec<Vec<u8>> = get_grid_definions(input)
		.map(|g| vec![g.1; usize::from(g.0)])
		.collect();

	let paths = grids
		.into_iter()
		.map(|g| get_total_path_count(g))
		.sum();

	FFResult::Num(paths)
}

fn get_grid_definions(input: &str) -> impl Iterator<Item=(u8, u8)> {
	input
		.lines()
		.map(|l| l.split_once(' ').unwrap())
		.map(|(a,b)| (a.parse::<u8>().unwrap(), b.parse::<u8>().unwrap()))
}

fn get_total_path_count(grid_dims: Vec<u8>) -> u64 {
	// Number of combinations moving one step through each dimension:
	// N = n! / (d1! * d2! * d3! * ...)
	// with n = total number of steps required (sum of all steps required per dimension)
	// and d1, d2, ... = steps required in that dimension

	let total_steps: u64 = grid_dims.iter().map(|d| u64::from(d - 1)).sum();
	let mut total_path_count = factorial(total_steps);
	for d in grid_dims.iter() {
		total_path_count /= factorial(u64::from(d - 1));
	}

	total_path_count
}

fn factorial(n: u64) -> u64 {
	(1..n).fold(n, |acc, n| acc * n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("2 2\r\n3 3\r\n2 3");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 11);
    }

	 #[test]
    fn part2_example1() {
		let input = String::from("2 2\r\n3 3\r\n2 3");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 108);
    }

	#[test]
    fn part3_example1() {
		let input = String::from("4 3");
        let result = solve_part3(&input);
		assert_eq!(u64::from(result), 2520);
    }
}