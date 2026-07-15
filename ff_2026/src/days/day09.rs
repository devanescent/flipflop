use std::{cmp::Ordering, collections::{HashMap, VecDeque}};
use std::collections::BinaryHeap;

use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let grid: HashMap<_,char> = input
		.lines()
		.enumerate()
		.map(|(y, l)| l.char_indices().map(move |(x, c)| ((i32::try_from(x).unwrap(), i32::try_from(y).unwrap()), c)))
		.flatten()
		.collect();
	
	let start = *grid.iter().find(|&(_, tile)| tile == &'S').unwrap().0;
	let end = *grid.iter().find(|&(_, tile)| tile == &'E').unwrap().0;

	let mut queue = VecDeque::new();
	queue.push_back((start, 0));
	
	let mut visited = HashMap::new();
	

	while !queue.is_empty() {
		let (top, dist) = queue.pop_front().unwrap();
		visited.insert(top, dist);

		for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
			let next = (top.0 + dx, top.1 + dy);
			let next_dist: i32 = dist + 1;
			if let Some(next_tile) = grid.get(&next) && (next_tile == &'.' || next_tile == &'E') {
				let vis = visited.get(&next);
				if vis.is_none() || vis.unwrap() > &next_dist {
					queue.push_back((next, next_dist));
				}
			}
		}
	}

	let shortest_dist_to_end = *visited.get(&end).unwrap();
	FFResult::Num(u64::try_from(shortest_dist_to_end).unwrap())
}

pub fn solve_part2(input: &String) -> FFResult {
	let grid: HashMap<_,char> = input
		.lines()
		.enumerate()
		.map(|(y, l)| l.char_indices().map(move |(x, c)| ((i32::try_from(x).unwrap(), i32::try_from(y).unwrap()), c)))
		.flatten()
		.collect();
	
	let start = *grid.iter().find(|&(_, tile)| tile == &'S').unwrap().0;
	let end = *grid.iter().find(|&(_, tile)| tile == &'E').unwrap().0;

	let mut queue = VecDeque::new();
	queue.push_back((start, 0));
	
	let mut visited = HashMap::new();

	while !queue.is_empty() {
		let (top, dist) = queue.pop_front().unwrap();

		for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
			let next_walk = (top.0 + dx, top.1 + dy);
			if let Some(next_tile) = grid.get(&next_walk) && (next_tile == &'.' || next_tile == &'E') {
				let vis = visited.get(&next_walk);
				if vis.is_none() || vis.unwrap() > &(dist + 1) {
					queue.push_back((next_walk, dist + 1));
					visited.insert(next_walk, dist + 1);
				}

				// Also try to teleport in that direction:
				let mut next_teleport = next_walk;
				let mut try_teleport_pos = next_teleport;
				while let Some(next_teleport_tile) = grid.get(&try_teleport_pos) && (next_teleport_tile == &'.' || next_teleport_tile == &'E' ||  next_teleport_tile == &'S') {
					next_teleport = try_teleport_pos;
					try_teleport_pos = (next_teleport.0 + dx, next_teleport.1 + dy);
				}

				if next_teleport != next_walk {
					let vis = visited.get(&next_teleport);
					let next_dist: i32 = dist + 1;
					if vis.is_none() || vis.unwrap() > &next_dist {
						queue.push_back((next_teleport, next_dist));
						visited.insert(next_teleport, next_dist);
					}
				}
			}
		}
	}
	let shortest_dist_to_end = *visited.get(&end).unwrap();
	FFResult::Num(u64::try_from(shortest_dist_to_end).unwrap())
}

#[derive(Eq, PartialEq)]
struct MazeProgress((i32, i32) /* Position */, usize /* Distance */, bool /* Portal at current position? */);
impl Ord for MazeProgress {
    fn cmp(&self, other: &Self) -> Ordering {
		// Invert comparison for max heap:
		other.1.cmp(&self.1)
    }
}

impl PartialOrd for MazeProgress {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn solve_part3(input: &String) -> FFResult {
	let grid: HashMap<_,char> = input
		.lines()
		.enumerate()
		.map(|(y, l)| l.char_indices().map(move |(x, c)| ((i32::try_from(x).unwrap(), i32::try_from(y).unwrap()), c)))
		.flatten()
		.collect();
	
	let start = *grid.iter().find(|&(_, tile)| tile == &'S').unwrap().0;
	let end = *grid.iter().find(|&(_, tile)| tile == &'E').unwrap().0;

	let mut queue: BinaryHeap<MazeProgress> = BinaryHeap::new();
	queue.push(MazeProgress(start, 0, false));
	
	let mut visited = HashMap::new();
	let mut shortest_dist_to_end = 0;

	while !queue.is_empty() {
		let MazeProgress(pos, dist, next_to_portal) = queue.pop().unwrap();
		
		// Because of MaxHeap, stop after the first time the end is reached:
		if pos == end { 
			shortest_dist_to_end = dist;
			break;
		}
		
		let mut beneath_wall = false;

		for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
			let next_walk = (pos.0 + dx, pos.1 + dy);
			if let Some(next_tile) = grid.get(&next_walk) {
				if next_tile == &'.' || next_tile == &'E' || next_tile == &'S' {
					// Walk to the next free tile:
					let next_dist = dist + 1;
					let vis = visited.get(&next_walk);
					if vis.is_none() || vis.unwrap() > &next_dist {
						queue.push(MazeProgress(next_walk, next_dist, false));
						visited.insert(next_walk, next_dist);
					}
				} else if !beneath_wall && next_tile == &'#' {
					beneath_wall = true;
				}

				// If there's a portal at the current position, it's possible to teleport in a straight line in two steps
				// (create a portal and step through the one at the current position)
				if next_to_portal {
					let mut next_teleport = next_walk;
					let mut try_teleport_pos = next_teleport;
					while let Some(next_teleport_tile) = grid.get(&try_teleport_pos) && (next_teleport_tile == &'.' || next_teleport_tile == &'E' || next_teleport_tile == &'S') {
						next_teleport = try_teleport_pos;
						try_teleport_pos = (next_teleport.0 + dx, next_teleport.1 + dy);
					}

					if next_teleport != next_walk {
						let vis = visited.get(&next_teleport);
						let next_dist = dist + 2;
						if vis.is_none() || vis.unwrap() > &next_dist {
							queue.push(MazeProgress(next_teleport, next_dist, true));
							visited.insert(next_teleport, next_dist);
						}
					}
				}
			}
		}

		if !next_to_portal && beneath_wall {
			// Create portal at the current position:
			queue.push(MazeProgress(pos, dist + 1, true));
		}
	}

	FFResult::Num(u64::try_from(shortest_dist_to_end).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#"###########
#S#.#...#.#
#.#.#.###.#
#.#.......#
#.#.#.#####
#...#.#..E#
###.#.#.###
#...#.#...#
#.###.#.#.#
#.#.....#.#
###########"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 24);
    }

	#[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 10);
    }

	#[test]
    fn part3_example1() {
		let input = String::from(r#"#######
#S....#
#####.#
#E#.#.#
#.###.#
#.....#
#######"#);
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 9);
    }
}