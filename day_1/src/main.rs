use std::collections::HashMap;

fn main() {
	let input = std::fs::read_to_string("inputs/day_1.txt").unwrap();
	println!("Part 1: {}", part_1(&input).unwrap());
	println!("Part 2: {}", part_2(&input).unwrap());
}

fn part_1(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
	let mut counts = HashMap::new();
	for l in input.lines() {
		let n = l.parse::<i64>()?;
		*counts.entry(n).or_default() += 1;
	}

	let mut counts: Vec<(i64, i64)> = counts.into_iter().collect();
	counts.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));
	let out = counts.iter().take(3).map(|(k, _)| k).product();

	Ok(out)
}

fn part_2(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
	let mut counts = HashMap::new();
	for l in input.lines() {
		let n = l.parse::<i64>()?;
		*counts.entry(n).or_default() += 1;
	}

	let mut counts: Vec<(i64, i64)> = counts.into_iter().collect();
	counts.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));
	let out = counts.iter().take(3).map(|(k, _)| k).product();

	Ok(out)
}
