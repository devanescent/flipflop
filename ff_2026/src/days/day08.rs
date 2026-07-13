use std::{collections::HashMap};
use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let total_population_size: u64 = single_evolution(input, 7);
	FFResult::Num(total_population_size)
}

pub fn solve_part2(input: &String) -> FFResult {
	let total_population_size: u64 = paired_evolution(input, 7);
	FFResult::Num(total_population_size)
}

pub fn solve_part3(input: &String) -> FFResult {
	let total_population_size: u64 = paired_evolution(input, 21);
	FFResult::Num(total_population_size)
}

fn single_evolution(input: &str, gens: usize) -> u64 {
	let all_evo_rules: Vec<_> = input
		.lines()
		.collect();

	let evo_rules: HashMap<_, _> = all_evo_rules
		// Group by evolution group:
		.chunk_by(|e1, e2| e1.chars().next().unwrap() == e2.chars().next().unwrap())
		// Take only the first evolution rule:
		.map(|x| x.iter().next().unwrap())
		.map(|l| l.split_once(' ').unwrap())
		.map(|(key, evolutions)| {
			(key.chars().next().unwrap(), evolutions.split(' ').map(|t| t.chars().next().unwrap()).collect::<Vec<_>>())
		})
		.collect();

	let mut population = HashMap::new();
	population.insert('A', 1);
	population.insert('B', 1);

	for _ in 0..gens {
		let mut next_population = HashMap::new();
		for (group, group_size) in population.iter() {
			if let Some(evo) = evo_rules.get(&group) {
				for e in evo.iter() {
					next_population.entry(*e).and_modify(|p| *p += group_size).or_insert(*group_size);
				}
			}
		}
		population = next_population;
	}

	population.iter().map(|(_, p)| p).sum::<u64>()
}

fn paired_evolution(input: &str, gens: usize) -> u64 {
	let evo_rules: HashMap<_, _> = input
		.lines()
		.map(|l| {
			let mut list = l.split(' ');
			let pair = (list.next().unwrap().chars().next().unwrap(), list.next().unwrap().chars().next().unwrap());
			(pair, list.map(|t| t.chars().next().unwrap()).collect::<Vec<_>>())
			
		})
		.collect();

	let mut population = HashMap::new();
	population.insert(('A', 'B'), 1);
	let mut total_population_size = 2u64;

	for _ in 0..gens {
		let mut next_population = HashMap::new();
		for (group, group_size) in population.iter() {
			let lookup_group = if evo_rules.contains_key(&group) { 
				group
			} else {
				&(group.1, group.0)
			};

			if let Some(evo) = evo_rules.get(lookup_group) {
				let mut next_group = (' ', group.0);
				for &e in evo.iter() {
					next_group = (next_group.1, e);
					next_population.entry(next_group).and_modify(|p| *p += group_size).or_insert(*group_size);
					total_population_size += group_size;
				}
				next_group = (next_group.1, group.1);
				next_population.entry(next_group).and_modify(|p| *p += group_size).or_insert(*group_size);
			}
		}
		population = next_population;
	}
	total_population_size
}
#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#"A A C
A B C
A C B
B B A B A
B C B A
C C B B"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 4102);
    }

	#[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 433);
    }

	#[test]
    fn part3_example1() {
		let input = get_input();
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 117302657);
    }
}