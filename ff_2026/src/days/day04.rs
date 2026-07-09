use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let leaves_above_cut = get_leaves_above_cut(input, 400);
	FFResult::Num(leaves_above_cut)
}

fn get_leaves_above_cut(input: &str, cut_height: usize) -> u64 {
	let flower: Vec<&str> = input.lines().collect();
	let leaves_above_cut = flower
		.iter()
		.rev()
		.skip(cut_height + 1)
		.filter(|&&f| f.contains("-o") || f.contains("o-"))
		.count();

	u64::try_from(leaves_above_cut).unwrap()
}

pub fn solve_part2(input: &String) -> FFResult {
	let flower: Vec<&str> = input.lines().collect();
	let leaves: Vec<&str> = flower
		.iter()
		.filter(|&f| f.contains("-o") || f.contains("o-"))
		.map(|s| s.to_owned())
		.collect();

	let swaps = leaves
		.chunk_by(|a,b| a == b)
		.count() - 1;

	FFResult::Num(u64::try_from(swaps).unwrap())
}

pub fn solve_part3(input: &String) -> FFResult {
	let flower: Vec<&str> = input.lines().collect();
	let mut leaves: Vec<&str> = flower
		.iter()
		.filter(|&f| f.contains("-o") || f.contains("o-"))
		.map(|s| s.to_owned())
		.collect();

	let mut climbs = 0;
	while leaves.len() > 0 {
		climbs += 1;

		let mut leaves_grouped_by_side: Vec<_> = leaves
			.chunk_by(|a,b| a == b)
			.map(|grp| grp.iter().collect::<Vec<_>>())
			.collect();

		// Jumping between sides removes the last leaf on that side:
		for grp in leaves_grouped_by_side.iter_mut() {
			grp.pop();
		}

		// Flatten the groups and group them again for the next climb:
		leaves = leaves_grouped_by_side
			.into_iter()
			.filter(|g| !g.is_empty())
			.flatten()
			.cloned()
			.collect();
	}
	
	FFResult::Num(climbs)
}

#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#"
		 \|/
		 -@-
		 /|\
		  |-o
		o-|
		o-|
		  |-o
		  |
		o-|
		  |-o
		  |-o
		o-|
		o-|
		  |
		o-|
		o-|
		  |
		o-|
		  |-o
		#####"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = get_leaves_above_cut(&input, 8);
        assert_eq!(result, 7);
    }

	#[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 6);
    }

	#[test]
    fn part3_example1() {
		let input = get_input();
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 5);
    }
}