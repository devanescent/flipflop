use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
	let max_strength = input
		.lines()
		.max_by_key(|&pw| get_password_score(pw, false))
		.unwrap();

	FFResult::Str(max_strength.to_string())
}

pub fn solve_part2(input: &String) -> FFResult {
	let max_strength = input
		.lines()
		.max_by_key(|&pw| get_password_score(pw, true))
		.unwrap();

	FFResult::Str(max_strength.to_string())
}

pub fn solve_part3(input: &String) -> FFResult {
	let append_char = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

	let mut scores = Vec::new();
	for a in append_char.chars() {
		let total_strength: usize = input
			.lines()
			.map(|pw| { let mut str = String::from(pw); str.push(a); str })
			.map(|pw| get_password_score(&pw, true))
			.sum();
		scores.push(total_strength);
	}

	let max_strength = *scores.iter().max().unwrap();
	FFResult::Num(u64::try_from(max_strength).unwrap())
}

fn get_password_score(pw: &str, extended_rules: bool) -> usize {
	let mut has_lowercase = false;
	let mut has_uppercase = false;
	let mut has_digit = false;
	let mut has_digit_7 = false;
	
	// Consecutive characters:
	let mut last_consecutive_char = ' ';
	let mut seq_len = 0;
	let mut max_seq_len = 0;

	for c in pw.chars() {
		if !has_lowercase && c.is_lowercase() { has_lowercase = true; }
		else if !has_uppercase && c.is_uppercase() { has_uppercase = true; }
		else if !has_digit && c.is_ascii_digit() { has_digit = true; }

		if extended_rules {
			if !has_digit_7 && c == '7' { has_digit_7 = true; }

			if c == last_consecutive_char {
				seq_len += 1;
			}
			
			if seq_len >= 3 && seq_len > max_seq_len {
				max_seq_len = seq_len;
			}
		
			if c != last_consecutive_char {
				last_consecutive_char = c;
				seq_len = 1;
			}
		}
	}

	let mut score =
		if has_lowercase { 1 } else { 0 } +
		if has_uppercase { 1 } else { 0 } +
		if has_digit { 1 } else { 0 } +
		if has_digit_7 && pw.chars().all(|c| !c.is_ascii_digit() || c == '7') { 7 } else { 0 };

	score += max_seq_len * max_seq_len;

	// Colors:
	if extended_rules && (pw.find("red").is_some() || pw.find("blue").is_some() || pw.find("green").is_some()) {
		score *= 3;
	}

	score * pw.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from("aaaaa111\r\nKs3SDblu\r\neowcdredkcasdblu\r\nde333333\r\n7dedlblu\r\no3klll\r\n8ebluered\r\nDkoGreenD7\r\ngreen037");
        let result = solve_part1(&input);
        assert_eq!(String::from(result), "DkoGreenD7");
    }

	#[test]
    fn part2_example1() {
		let input = String::from("aaaaa111\r\nKs3SDblu\r\neowcdredkcasdblu\r\nde333333\r\n7dedlblu\r\no3klll\r\n8ebluered\r\nDkoGreenD7\r\ngreen037");
        let result = solve_part2(&input);
        assert_eq!(String::from(result), "de333333");
    }

	#[test]
    fn part3_example1() {
		let input = String::from("aaaaa111\r\nKs3SDblu\r\neowcdredkcasdblu\r\nde333333\r\n7dedlblu\r\no3klll\r\n8ebluered\r\nDkoGreenD7\r\ngreen037");
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 1453);
    }
}