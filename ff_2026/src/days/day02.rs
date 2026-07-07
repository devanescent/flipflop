use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let mut wall = vec![0; 100];
	let wall_len = wall.len();

	let mut laser_robot_pos = 0;
	for instr in input.chars() {
		laser_robot_pos = update_pos(laser_robot_pos, instr, wall_len);
		wall[laser_robot_pos] += 1;
	}

	FFResult::Num(get_hottest_wall_temp_value(&wall))
}

pub fn solve_part2(input: &String) -> FFResult {
	let wall_len = 100;
	let mut laser_robot_pos = 0;
	let mut wall_robot_pos = 0;

	let mut laser_robot_instr = input.chars();
	let mut wall_robot_instr = input.chars().rev();

	let mut robot_wall_heat_count = 0;
	for _ in 0..input.len() {
		if let Some(instr) = laser_robot_instr.next() {
			laser_robot_pos = update_pos(laser_robot_pos, instr, wall_len);
		}

		if let Some(instr) = wall_robot_instr.next() {
			wall_robot_pos = update_pos(wall_robot_pos, instr, wall_len);
		}

		if laser_robot_pos == wall_robot_pos {
			robot_wall_heat_count += 1;
		}
	}

	FFResult::Num(robot_wall_heat_count)
}

pub fn solve_part3(input: &String) -> FFResult {
	let mut wall = vec![0; 100];
	let wall_len = wall.len();

	let mut laser_robot_pos = 0;
	let mut wall_robots_instr = input.chars().rev();
	let mut wall_offset = 0;

	for instr in input.chars() {
		laser_robot_pos = update_pos(laser_robot_pos, instr, wall_len);

		if let Some(wall_instr) = wall_robots_instr.next() {
			wall_offset = update_pos(wall_offset, wall_instr, wall_len);
		}

		wall[(laser_robot_pos + wall_len - wall_offset) % wall_len] += 1;
	}

	FFResult::Num(get_hottest_wall_temp_value(&wall))
}

fn update_pos(pos: usize, instr: char, wall_len: usize) -> usize {
	if instr == '>' {
		(pos + 1) % wall_len
	} else {
		(pos + wall_len - 1) % wall_len
	}
}

fn get_hottest_wall_temp_value(wall: &Vec<usize>) -> u64 {
	let hottest_wall = wall.iter().max().unwrap();
	let hottest_wall_index = wall.iter().position(|w| w == hottest_wall).unwrap();
	u64::try_from((hottest_wall_index + 1) * hottest_wall).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("><>><<>><<<>>>>><><><><><>>>>>");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 12);
    }

	#[test]
    fn part2_example1() {
		let input = String::from("><>><<>><<<>>>>><><><><><>>>>>");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 3);
    }

	#[test]
    fn part3_example1() {
		let input = String::from("><>><<>><<<>>>>><><><><><>>>>>");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 1358);
    }
}