use itertools::Itertools;
use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let coords = get_coords(input, false);
	FFResult::Num(get_total_dist(&coords, false))
}

pub fn solve_part2(input: &String) -> FFResult {
	let coords = get_coords(input, false);
	FFResult::Num(get_total_dist(&coords, true))
}

pub fn solve_part3(input: &String) -> FFResult {
	let coords = get_coords(input, true);
	FFResult::Num(get_total_dist(&coords, true))
}

fn get_coords(input: &String, sort: bool) -> Vec::<(u64, u64)> {
	let coords= input
		.lines()
		.map(|l| l.split_once(',').unwrap())
		.map(|(x, y)| (x.parse::<u64>().unwrap(), y.parse::<u64>().unwrap()));

	if !sort {
		coords.collect()
	} else {
		coords.sorted_by(|(x1, y1), (x2, y2)| Ord::cmp(&(*x1 + *y1), &(*x2 + *y2))).collect()
	}
}

fn get_total_dist(coords: &Vec::<(u64, u64)>, allow_diagonal: bool) -> u64 {
	let mut pos = (0u64, 0u64);
	let mut total_dist = 0u64;
	for coord in coords {
		let dx = (pos.0).abs_diff(coord.0);
		let dy = (pos.1).abs_diff(coord.1);
		total_dist += 
		if !allow_diagonal {
			dx + dy
		} else if dx < dy {
			dx + dy.abs_diff(dx)
		} else {
			dy + dx.abs_diff(dy)
		};
		pos = *coord;
	}
	total_dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("3,3\r\n9,9\r\n6,6");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 24);
    }

	#[test]
    fn part2_example1() {
		let input = String::from("3,3\r\n9,9\r\n6,6");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 12);
    }
	
	#[test]
    fn part3_example1() {
		let input = String::from("3,3\r\n9,9\r\n6,6");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 9);
    }
}