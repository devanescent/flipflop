use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let birds = get_total_bird_count(input, 1, 100);
	FFResult::Num(birds)
}

pub fn solve_part2(input: &String) -> FFResult {
	let birds = get_total_bird_count(input, 1000, 3600);
	FFResult::Num(birds)
}

pub fn solve_part3(input: &String) -> FFResult {
	let birds = get_total_bird_count(input, 1000, 31556926);
	FFResult::Num(birds)
}

fn get_total_bird_count(input: &str, photo_count: i64, delay_seconds: i64) -> u64 {
	let sky_size = 1000;
	let frame_size = 500;

	let bird_velocities: Vec<(i64, i64)> = input
		.lines()
		.map(|l| l.split_once(',').unwrap())
		.map(|(dx,dy)| (dx.parse::<i64>().unwrap(), dy.parse::<i64>().unwrap()))
		// Convert negative velocities into positives (assumes no velocity is larger the sky size):
		.map(|(dx, dy)| ((dx + sky_size) % sky_size, (dy + sky_size) % sky_size))
		.collect();

	let mut birds: Vec<(i64, i64)> = vec![(0i64, 0i64); bird_velocities.len()];
	let mut total_bird_count = 0;
	
	for _img in 0..photo_count {
		for b in 0..birds.len() {
			let x = (birds[b].0 + bird_velocities[b].0 * delay_seconds) % sky_size;
			let y = (birds[b].1 + bird_velocities[b].1 * delay_seconds) % sky_size;
			birds[b] = (x, y);
		}

		let frame_min = (sky_size - frame_size) / 2;
		let frame_max = sky_size - ((sky_size - frame_size) / 2) - 1;
		
		let birds_in_frame = birds
			.iter()
			.filter(|b| b.0 >= frame_min && b.0 <= frame_max && b.1 >= frame_min && b.1 <= frame_max)
			.count();

		total_bird_count += birds_in_frame;
	}

	u64::try_from(total_bird_count).unwrap()
}