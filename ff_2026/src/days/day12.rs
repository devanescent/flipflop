use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let mut host_nums = Vec::new();
	let mut bingo_cards = Vec::new();

	let mut is_host_num = true;
	for line in input.lines() {
		if line.is_empty() {
			// Empty line separates host numbers and bingo cards
			is_host_num = false;
			continue;
		}

		if is_host_num {
			// Line contains numbers the host calls
			for n in line.split_ascii_whitespace().map(|n| n.parse::<u16>().unwrap()) {
				host_nums.push(n);
			}
		} else {
			// Line is a bingo card
			bingo_cards.push(line.split_ascii_whitespace()
				.enumerate()
				.map(|(idx, n)| BingoCardNumber { 
					val: n.parse::<u16>().unwrap(),
					pos: vec![(idx % 5) as u8, (idx / 5) as u8],
					marked: false 
				})
				.collect::<Vec<_>>()
			);
		}
	}

	let mut total_bingos = 0;
	let mut last_host_num = 0u64;
	for num in host_nums {
		// Mark number on every card:
		let dims = 2;
		for card in bingo_cards.iter_mut() {
			if let Some(idx) = card.iter().position(|card_num| card_num.val == num && !card_num.marked) {
				card[idx].marked = true;

				// Check axis-aligned lines:
				for d in 0..dims {
					if card.iter().filter(|&c| c.pos[d] == card[idx].pos[d]).all(|c| c.marked) {
						total_bingos += 1;
					}
				}

				// Main diagonal:
				if card.iter().filter(|&c| c.pos[0] == c.pos[1]).all(|c| c.marked) &&
				   card.iter().filter(|&c| c.pos[0] == c.pos[1]).any(|c| card[idx].pos == c.pos) {
					total_bingos += 1;
				}

				// Off diagonal
				if card.iter().filter(|&c| c.pos[0] + c.pos[1] == 4).all(|c| c.marked) &&
				   card.iter().filter(|&c| c.pos[0] == c.pos[1]).any(|c| card[idx].pos == c.pos) {
					total_bingos += 1;
				}
			}
		}

		if total_bingos >= 5 {
			last_host_num = num as u64;
			break;
		}
	}

	FFResult::Num(last_host_num)
}

pub fn solve_part2(input: &String) -> FFResult {
	let mut host_nums = Vec::new();
	let mut bingo_cubes = Vec::new();

	let mut is_host_num = true;
	let mut bingo_cube = Vec::new();
	let mut cube_z = 0;

	for line in input.lines() {
		if line.is_empty() {
			// Empty line separates host numbers and bingo cubes
			is_host_num = false;
			continue;
		}

		if is_host_num {
			// Line contains numbers the host calls
			for n in line.split_ascii_whitespace().map(|n| n.parse::<u16>().unwrap()) {
				host_nums.push(n);
			}
		} else {
			// Line is a layer in the bingo cube:
			for (idx, n) in line.split_ascii_whitespace().enumerate() {
				bingo_cube.push(BingoCardNumber { 
					val: n.parse::<u16>().unwrap(),
					pos: vec![(idx % 5) as u8, (idx / 5) as u8, cube_z],
					marked: false 
				});
			}
			cube_z += 1;
			if cube_z == 5 {
				bingo_cubes.push(bingo_cube);
				bingo_cube = Vec::new();
				cube_z = 0;
			}
		}
	}

	let mut total_bingos = 0;
	let mut last_host_num = 0u64;
	for num in host_nums {
		// Mark number on every card:
		let dims = 3;
		for cube in bingo_cubes.iter_mut() {
			if let Some(idx) = cube.iter().position(|card_num| card_num.val == num && !card_num.marked) {
				cube[idx].marked = true;

				for d in 0..dims {
					// Check axis-aligned lines:
					if cube.iter().filter(|&c| c.pos[d] == cube[idx].pos[d] && c.pos[(d + 1) % dims] == cube[idx].pos[(d + 1) % dims]).all(|c| c.marked) {
						total_bingos += 1;
					}

					// Check diagonals that lie on a plane in 2 dimensions:
					// Main diagonal:
					if cube.iter().filter(|&c| c.pos[d] == cube[idx].pos[d] && c.pos[(d + 1) % dims] == c.pos[(d + 2) % dims]).all(|c| c.marked) && 
					   cube.iter().filter(|&c| c.pos[d] == cube[idx].pos[d] && c.pos[(d + 1) % dims] == c.pos[(d + 2) % dims]).any(|c| cube[idx].pos == c.pos) {
						total_bingos += 1;
					}

					// Off diagonal
					if cube.iter().filter(|&c| c.pos[d] == cube[idx].pos[d] && c.pos[(d + 1) % dims] + c.pos[(d + 2) % dims] == 4).all(|c| c.marked) && 
					   cube.iter().filter(|&c| c.pos[d] == cube[idx].pos[d] && c.pos[(d + 1) % dims] + c.pos[(d + 2) % dims] == 4).any(|c| cube[idx].pos == c.pos) {
						total_bingos += 1;
					}

					// Off-diagonals through the center of the cube in 3 dimensions:
					if cube.iter().filter(|&c| c.pos[d] == c.pos[(d + 1) % dims] && c.pos[d] + c.pos[(d + 2) % dims] == 4).all(|c| c.marked) && 
					   cube.iter().filter(|&c| c.pos[d] == c.pos[(d + 1) % dims] && c.pos[d] + c.pos[(d + 2) % dims] == 4).any(|c| cube[idx].pos == c.pos) {
						total_bingos += 1;
					}
					
				}

				// Main diagonal through the center of the cube in 3 dimensions:
				if cube.iter().filter(|&c| c.pos[0] == c.pos[1] && c.pos[1] == c.pos[2]).all(|c| c.marked) && 
					cube.iter().filter(|&c| c.pos[0] == c.pos[1] && c.pos[1] == c.pos[2]).any(|c| cube[idx].pos == c.pos) {
					total_bingos += 1;
				}
			}
		}

		if total_bingos >= 5 {
			last_host_num = num as u64;
			break;
		}
	}

	FFResult::Num(last_host_num)
}

pub fn solve_part3(_input: &String) -> FFResult {
	FFResult::Num(0)
}

struct BingoCardNumber {
	val: u16,
	pos: Vec<u8>, // Position of this number on the bingo card (x,y) / cube (x,y,z)
	marked: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

	fn get_input() -> String {
		String::from(r#"62 121 64 51 86 85 36 31 8 113 71 72 75 101 115 44 52 78 26 80 116 98 79 17 77
110 91 10 9 55 74 107 67 93 54 81 25 58 82 56 5 89 32 14 119 48 35 109 47 21
6 69 40 92 68 18 105 66 41 90 22 30 63 57 15 28 125 76 49 65 123 20 16 99 24
108 96 53 87 60 38 73 59 94 83 100 33 111 46 4 106 124 27 104 84 88 42 1 118 12
70 37 39 112 19 7 97 11 114 95 3 120 50 2 61 117 122 102 13 45 103 29 34 23 43

82 39 88 103 71 76 108 109 104 34 49 58 85 107 121 105 67 18 77 118 30 117 26 29 55
6 43 23 96 100 2 47 11 37 24 4 73 120 81 60 112 106 12 92 57 1 54 16 40 31
13 17 3 111 78 56 115 102 124 33 8 122 75 61 25 89 64 20 119 46 113 87 116 44 53
66 38 94 91 36 93 5 45 32 62 42 69 63 28 14 72 86 74 79 9 50 84 80 35 41
10 97 21 83 70 48 90 7 125 15 52 22 51 101 99 19 68 110 114 123 27 65 95 98 59"#)
	}

    #[test]
    fn part1_example1() {
		let input = get_input();
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 49);
    }

	#[test]
    fn part2_example1() {
		let input = get_input();
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 63);
    }
}