use std::collections::HashSet;

use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let map: Vec<_> = input.lines().collect();
	let visited = get_loop(&map, None, 0);
	let loop_len = visited.iter().count();
	FFResult::Num(u64::try_from(loop_len).unwrap())
}

pub fn solve_part2(input: &String) -> FFResult {
	let map: Vec<_> = input.lines().collect();
	let best_loop_len = get_best_loop_len(&map, 0);
	FFResult::Num(u64::try_from(best_loop_len).unwrap())
}

pub fn solve_part3(input: &String) -> FFResult {
	let map: Vec<_> = input.lines().collect();
	let best_loop_len = get_best_loop_len(&map, 3);
	FFResult::Num(u64::try_from(best_loop_len).unwrap())
}

fn get_best_loop_len(map: &Vec<&str>, illegal_right_turns: usize) -> usize {
	let visited = get_loop(&map, None, illegal_right_turns);
	let mut best_loop_len = visited.iter().count();

	for &v in visited.iter() {
		// Check if at the map boundaries:
		if v.0 == 0 || v.0 == map[0].len() - 1 || v.1 == 0 || v.1 == map.iter().count() - 1 {
			// Not allowed to change the map at this position:
			continue;
		}

		for change_dir in ["^", ">", "v", "<"] {
			if map[v.1].get(v.0..v.0 + 1).unwrap() != change_dir {
				let new_loop_len = get_loop(&map, Some((v.0, v.1, change_dir)), illegal_right_turns).iter().count();
				if new_loop_len > best_loop_len {
					best_loop_len = new_loop_len;
				}
			}
		}
	}

	best_loop_len
}

fn get_loop(map: &Vec<&str>, map_change_opt: Option<(usize, usize, &str)>, illegal_right_turns: usize) -> HashSet<(usize, usize)> {
	let mut visited = HashSet::new();

	let mut pos = (0,0);
	let mut remaining_right_turn_attempts = illegal_right_turns;
	while !visited.contains(&pos) || remaining_right_turn_attempts > 0 {
		let mut dir = if let Some(map_change) = map_change_opt 
			&& map_change.0 == pos.0 && map_change.1 == pos.1 {
			map_change.2
		} else {
			map[pos.1].get(pos.0..pos.0 + 1).unwrap()
		};
		
		if !visited.insert(pos) {
			remaining_right_turn_attempts -= 1;

			// Only actually make a right turn if position is not on the edge of the map,
			// otherwise the attempt is lost!
			if pos.0 > 0 && pos.0 < map[0].len() - 1 && pos.1 > 0 && pos.1 < map.iter().count() - 1 {
				dir = match dir {
					">" => "v",
					"<" => "^",
					"^" => ">",
					"v" => "<",
					d=> d
				};
			}
		}

		pos = match dir {
			">" => (pos.0 + 1, pos.1),
			"<" => (pos.0 - 1, pos.1),
			"^" => (pos.0, pos.1 - 1),
			"v" => (pos.0, pos.1 + 1),
			_ => pos
		};
	}

	visited
}

#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#">>>>vvv>vv
>^>>>>>>>v
>>^<>vvv>v
^^^>>vv>^v
^<<<v>vv>v
^<>^<>v>v<
>^^<<<<<vv
^^^<^v<<>v
^v<^<<vvvv
^<^<<<<<<<"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 45);
    }

	 #[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 49);
    }

	#[test]
    fn part3_example1() {
		let input = get_input();
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 66);
    }
}