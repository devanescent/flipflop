use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("No file 'input.txt' found in project directory");
    let res1 = ff_2025::day01::solve_part1(&input);
    let res2 = ff_2025::day01::solve_part2(&input);
    let res3 = ff_2025::day01::solve_part3(&input);
    println!("{} {} {}", res1, res2, res3);
}
