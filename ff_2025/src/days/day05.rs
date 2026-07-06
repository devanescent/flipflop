use std::collections::{HashMap, HashSet};
use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let input = input.trim();
	let tunnels = get_tunnels(input);
	
	let mut pos = 0;
	let mut total_dist = 0;
	while pos < input.len() {
		let exit = tunnels[pos];
		total_dist += pos.abs_diff(exit);
		pos = exit + 1;
	}
	FFResult::Num(u64::try_from(total_dist).unwrap())
}

pub fn solve_part2(input: &String) -> FFResult {
	let input = input.trim();
	let tunnels = get_tunnels(input);
	
	let mut pos = 0;
	let mut used_tunnels = HashSet::new();
	while pos < input.len() {
		used_tunnels.insert(input.chars().nth(pos).unwrap());
		pos = tunnels[pos] + 1;
	}

	// Used to remove duplicates from the above string:
	let mut set = HashSet::new();
	let unused_tunnels: String = input.chars().filter(|c| set.insert(*c) && !used_tunnels.contains(c)).collect();

	FFResult::Str(String::from(unused_tunnels))
}

pub fn solve_part3(input: &String) -> FFResult {
	let input = input.trim();
	let tunnels = get_tunnels(input);
	
	let mut pos = 0;
	let mut total_dist = 0i64;
	while pos < input.len() {
		let exit = tunnels[pos];
		let tunnel_dist = i64::try_from(pos.abs_diff(exit)).unwrap();
		if input.chars().nth(pos).unwrap().is_uppercase() {
			// Powered tunnel:
			total_dist -= tunnel_dist;
		} else {
			total_dist += tunnel_dist;
		}
		pos = exit + 1;
	}
	FFResult::Str(total_dist.to_string())
}

fn get_tunnels(input: &str) -> Vec<usize> {
	let mut tunnels = vec![0; input.len()];

	let mut open_tunnels = HashMap::new();
	for (i, c) in input.char_indices() {
		if let Some(other_entry) = open_tunnels.get(&c) {
			tunnels[i] = *other_entry;
			tunnels[*other_entry] = i;
		} else {
			open_tunnels.insert(c, i);
		}
	}

	tunnels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("ABccksiPiBAksP");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 38);
    }

	 #[test]
    fn part2_example1() {
		let input = String::from("ABccksiPiBAksP");
        let result = solve_part2(&input);
        assert_eq!(String::from(result), "Bc");
    }

	#[test]
    fn part3_example1() {
		let input = String::from("ABccksiPiBAksP");
        let result = solve_part3(&input);
        assert_eq!(String::from(result), "-6");
    }
}