use std::collections::VecDeque;

use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let snake = create_and_move_snake(input, true, false, false);
	FFResult::Num(snake.sushi_eaten)
}

pub fn solve_part2(input: &String) -> FFResult {
	let snake = create_and_move_snake(input, false, true, false);
	FFResult::Num(u64::try_from(snake.body.len()).unwrap())
}

pub fn solve_part3(input: &String) -> FFResult {
	let snake = create_and_move_snake(input, false, true, true);
	FFResult::Num(u64::try_from(snake.body.len()).unwrap() * snake.eaten_itself)
}

struct Snake {
	pub body: VecDeque<(usize, usize)>,
	pub sushi_eaten: u64,
	pub eaten_itself: u64
}

fn create_and_move_snake(input: &str, first_half_only: bool, grow_when_eat: bool, allow_eat_itself: bool) -> Snake {
	let directions: Vec<_> = input.lines().next().unwrap().chars().collect();
	let mut sushis = input.lines().skip(2)
		.map(|l| l.split_once(',').unwrap())
		.map(|(x,y)| (x.parse::<usize>().unwrap(), y.parse::<usize>().unwrap()))
		.into_iter();
	
	let mut snake = Snake {
		body: VecDeque::new(),
		sushi_eaten: 0,
		eaten_itself: 0
	};
	snake.body.push_back((0,0));

	let mut next_sushi_opt = sushis.next();

	let directions_count = directions.len();
	for d in directions.iter()
		.take(if first_half_only { directions_count / 2 } else { directions_count })
		.into_iter() {
		
		let head = snake.body.front().unwrap();
		let next_pos = match d {
			'^' => (head.0, head.1 + 1),
			'>' => (head.0 + 1, head.1),
			'v' => (head.0, head.1 - 1),
			'<' => (head.0 - 1, head.1),
			_ => *head
		};

		// Check if next_pos was already part of the rest of the snake:
		// (ignore the last part of the tail, because it will move out of the way when the snake moves)
		if let Some(bite_pos) = snake.body.iter()
			.take(snake.body.len() - 1)
			.position(|&s| s == next_pos) {
			if allow_eat_itself {
				snake.body.drain(bite_pos..);
				snake.eaten_itself += 1;
			} else {
				// Snake dies if it is not allowed to eat itself:
				break;
			}
		}

		// Move forward:
		snake.body.push_front(next_pos);

		if let Some(next_sushi) = next_sushi_opt && next_pos == next_sushi {
			snake.sushi_eaten += 1;
			next_sushi_opt = sushis.next();
			
			if grow_when_eat {
				continue;
			}
		}
		
		snake.body.pop_back();
	}

	snake
}


#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#">>>^>>v<^<^>>>>v<^^>vv>^<^^^^^<^<vv>^^^>

3,0
5,1
5,0
3,2
7,1
6,1
7,3
7,1
7,6
5,8
5,7
6,6
7,9"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 7);
    }

	#[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 7);
    }

	#[test]
    fn part3_example1() {
		let input = get_input();
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 18);
    }
}