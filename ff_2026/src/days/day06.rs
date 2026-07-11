use std::collections::{HashMap, HashSet, VecDeque};

use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let binary_number: u64 = get_lights_number(input, false, false);
	FFResult::Num(binary_number)
}

pub fn solve_part2(input: &String) -> FFResult {
	let binary_number: u64 = get_lights_number(input, true, false);
	FFResult::Num(binary_number)
}

pub fn solve_part3(input: &String) -> FFResult {
	let binary_number: u64 = get_lights_number(input, true, true);
	FFResult::Num(binary_number)
}

fn get_lights_number(input: &str, bt_enabled: bool, prime_check: bool) -> u64 {
	let components: Vec<_> = input
		.lines()
		.enumerate()
		.map(|(y, l)| l.char_indices().map(move |(x,c)| (i32::try_from(x).unwrap(), i32::try_from(y).unwrap(),c)))
		.flatten()
		.collect();

	let mut gears: HashMap<_,_> = components
		.iter()
		.filter(|&c| c.2 == '#' || c.2 == 'S' || (bt_enabled && c.2 == '3'))
		.map(|&c| ((c.0, c.1), GearRotationDirection::None))
		.collect();

	let bluetooth_connections: Vec<_> =
		if !bt_enabled { 
			Vec::new()
		}  else {
			components
				.iter()
				.filter(|&c| c.2.is_ascii_lowercase())
				.map(|&bt| {
					let bt_in = (bt.0, bt.1);
					let bt_out_name = bt.2.to_ascii_uppercase();
					let bt_out_comp = components.iter().find(|c| c.2 == bt_out_name).unwrap();
					(bt_in, (bt_out_comp.0, bt_out_comp.1))
				})
				.collect()
		};

	// For counting size of connected gear groups:
	let mut bt_queue = VecDeque::new();
	let mut is_bt_group = false;
	let mut current_group = HashSet::new();
	let mut current_group_bt_inputs = Vec::new();

	let starting_gear = components.iter().find(|&c| c.2 == 'S').unwrap();
	gears.entry((starting_gear.0, starting_gear.1)).and_modify(|e| *e = GearRotationDirection::Left);

	let mut gear_stack: Vec<_> = Vec::new();
	gear_stack.push(((starting_gear.0, starting_gear.1), GearRotationDirection::Left));

	while !gear_stack.is_empty() {
		let top = gear_stack.pop().unwrap();
		if bt_enabled && is_bt_group {
			current_group.insert(top.0);
		}

		let adj_rotation = if top.1 == GearRotationDirection::Left { GearRotationDirection::Right } else { GearRotationDirection::Left };

		// Update adjacent gears' rotations:
		for adj in [(0,1), (1,0), (0,-1), (-1,0)].iter() {
			let adj_pos = (top.0.0 + adj.0, top.0.1 + adj.1);
			if let Some(g) = gears.get_mut(&adj_pos) {
				if *g == GearRotationDirection::None {
					*g = adj_rotation;
					gear_stack.push((adj_pos, adj_rotation));
				}
			}

			// Transmit current gear's rotation via bluetooth:
			if let Some((_, bt_out)) = bluetooth_connections.iter().find(|&(bt_in, _)| bt_in == &adj_pos) {
				current_group_bt_inputs.push((*bt_out, top.1));
			}
		}

		// If current gear group is processed, continue with next bluetooth group:
		if bt_enabled && gear_stack.is_empty() {
			if prime_check && is_bt_group && is_prime(current_group.iter().count() - 1) { // -1 to size for the bluetooth output connected to the group
				// Disable all gears of the current group:
				for g in current_group.into_iter() {
					if let Some(gear_rot) = gears.get_mut(&g) {
						*gear_rot = GearRotationDirection::None;
					}
				}
			} else {
				// For starting group, bluetooth groups of non-prime size or if prime check is not enabled:
				// push all outputs from the current group onto the bluetooth queue
				for bt_out in current_group_bt_inputs.iter() {
					bt_queue.push_back(*bt_out);
				}
			}

			current_group_bt_inputs.clear();

			// Every group after the first starting group is a bluetooth group:
			is_bt_group = true;
			current_group = HashSet::new();

			if let Some(next_bt) = bt_queue.pop_front() {
				gear_stack.push(next_bt);
			}
		}
	}

	// For each light, check if there are adjacent gears to it:
	let mut lights: HashMap<_,_> = components
		.iter()
		.filter(|&c| c.2 == '*')
		.map(|&c| ((c.0, c.1), LightState::Off))
		.collect();

	for (l_pos, l_state) in lights.iter_mut() {
		for adj in [(0,1), (1,0), (0,-1), (-1,0)].iter() {
			let adj_pos = (l_pos.0 + adj.0, l_pos.1 + adj.1);
			if let Some(g) = gears.get(&adj_pos) && *g != GearRotationDirection::None {
				*l_state = if g == &GearRotationDirection::Left { LightState::Low } else if g == &GearRotationDirection::Right { LightState::High } else { LightState::Off };
				break;
			}
		}
	}

	// Convert light states to binary number:
	let mut lights_on: Vec<_> = lights
		.into_iter()
		.filter(|(_, state)| state != &LightState::Off)
		.map(|(pos, state)| (pos, if state == LightState::Low { 0 } else { 1 }))
		.collect();
	lights_on.sort_by(|(a_pos, _), (b_pos, _)| if a_pos.1 != b_pos.1 { a_pos.1.cmp(&b_pos.1) } else { a_pos.0.cmp(&b_pos.0) });

	lights_on
		.iter()
		.rev()
		.enumerate()
		.map(|(i, (_, hl))| hl << i)
		.sum()
}

fn is_prime(n: usize) -> bool {
	if n == 1 { return false; }
	
	// Numbers are assumed not to be too large...
	for k in 2..n {
		if n % k == 0 { return false; }
	}
	true
}

#[derive(PartialEq, Clone, Copy)]
enum LightState {
	Off,
	Low,
	High
}

#[derive(PartialEq, Clone, Copy)]
enum GearRotationDirection {
	None,
	Right,
	Left
}

#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#";&%,&/<.%~&|-!-;-+`.
=#######:@#=*3333,%!
@*+;|.|####.!3,33A&^
-<a|*!~#`!#~`3*-3|/;
S##########*@/!`-|`-
,,|@:#./,@#,,@B=@!%@
<3C!*#`~=*#;./333*.@
%3@&/#*:`~#^|/+3<!&=
|33*><:b###<<c333*~|
<&&@/:!|``:/:&:&&`,&"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 4);
    }

	#[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 1195);
    }

	#[test]
    fn part3_example1() {
		let input = get_input();
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 148);
    }
}