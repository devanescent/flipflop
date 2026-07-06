use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let reheat_seconds = input
		.lines()
		.map(|l| l.parse::<u64>().unwrap())
		.map(|temp| adjust_coffee_temp(temp, 60, false))
		.sum();
	
	FFResult::Num(reheat_seconds)
}

pub fn solve_part2(input: &String) -> FFResult {
	let heat_or_cool_seconds = input
		.lines()
		.map(|l| l.parse::<u64>().unwrap())
		.map(|temp| adjust_coffee_temp(temp, 60, true))
		.sum();
	
	FFResult::Num(heat_or_cool_seconds)
}

pub fn solve_part3(input: &String) -> FFResult {
	let lines: Vec<u64> = input.lines().map(|l| l.parse::<u64>().unwrap()).collect();

	let temp_count = lines.len() / 2;
	let heat_or_cool_seconds = lines
		.iter().take(temp_count)
		.enumerate()
		.map(|(i, &temp)| adjust_coffee_temp(temp, lines[i + temp_count], true))
		.sum();
	
	FFResult::Num(heat_or_cool_seconds)
}

fn adjust_coffee_temp(temp: u64, target_temp: u64, allow_cooling: bool) -> u64 {
	if temp < target_temp {
		target_temp - temp
	} else if allow_cooling && temp > target_temp {
		(temp - target_temp) * 5
	} else {
		0
	}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("41\r\n87\r\n93\r\n104\r\n46\r\n102\r\n65\r\n105\r\n81\r\n36\r\n66\r\n46\r\n60\r\n65\r\n64\r\n64\r\n61\r\n73\r\n55\r\n69");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 76);
    }

	#[test]
    fn part2_example1() {
		let input = String::from("41\r\n87\r\n93\r\n104\r\n46\r\n102\r\n65\r\n105\r\n81\r\n36\r\n66\r\n46\r\n60\r\n65\r\n64\r\n64\r\n61\r\n73\r\n55\r\n69");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 1371);
    }

	#[test]
    fn part3_example1() {
		let input = String::from("41\r\n87\r\n93\r\n104\r\n46\r\n102\r\n65\r\n105\r\n81\r\n36\r\n66\r\n46\r\n60\r\n65\r\n64\r\n64\r\n61\r\n73\r\n55\r\n69");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 1141);
    }
}