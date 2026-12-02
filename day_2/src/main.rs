fn main() {
	let input = std::fs::read_to_string("inputs/day_2.txt").unwrap();
	let input = input.trim();
	println!("Part 1: {}", part_1(input).unwrap());
	println!("Part 2: {}", part_2(input).unwrap());
}

fn part_1(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
	let distance = count_distances(input.bytes().map(color_to_idx));
	Ok(distance)
}

fn count_distances(indexes: impl Iterator<Item = i64>) -> i64 {
	let mut distance = 0;
	let mut prev_idx = 0;

	for idx in indexes {
		let travel = if idx != prev_idx {
			(idx - prev_idx).rem_euclid(6)
		} else {
			6
		};
		distance += travel;
		prev_idx = idx;
	}

	distance
}

fn color_to_idx(b: u8) -> i64 {
	match b {
		b'r' => 0,
		b'o' => 1,
		b'y' => 2,
		b'g' => 3,
		b'b' => 4,
		b'v' => 5,
		_ => panic!("{}", b as char),
	}
}

fn part_2(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
	let input_idxs: Vec<i64> = input.bytes().map(color_to_idx).collect();

	let mut counts = [0_i64; 6];
	for idx in input_idxs {
		counts[idx as usize] += 1;
	}

	let mut distances = 0;
	let mut last_idx = 0;
	distances += counts[0] * 6;
	for (idx, c) in counts.into_iter().enumerate().skip(1).rev() {
		let idx = idx as i64;
		if c == 0 {
			continue;
		}
		let travel = (idx - last_idx).rem_euclid(6);
		distances += travel + ((c - 1) * 6);
		last_idx = idx;
	}

	Ok(distances)
}

#[cfg(test)]
mod tests {
	#[test]
	fn part_1_t1() {
		const INPUT: &str = r#"obbvb"#;
		let result = super::part_1(INPUT).unwrap();
		let expected = 16;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t2() {
		const INPUT: &str = r#"roygbv"#;
		let result = super::part_1(INPUT).unwrap();
		let expected = 11;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t3() {
		const INPUT: &str = r#"vbgyor"#;
		let result = super::part_1(INPUT).unwrap();
		let expected = 30;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t4() {
		const INPUT: &str = r#"vvvvvv"#;
		let result = super::part_1(INPUT).unwrap();
		let expected = 35;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t1() {
		const INPUT: &str = r#"rybryb"#;
		let result = super::part_2(INPUT).unwrap();
		let expected = 32;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t2() {
		const INPUT: &str = r#"vrvbvg"#;
		let result = super::part_2(INPUT).unwrap();
		let expected = 33;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t3() {
		const INPUT: &str = r#"groovyyoyo"#;
		let result = super::part_2(INPUT).unwrap();
		let expected = 55;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t4() {
		const INPUT: &str = r#"roygbvroygbvroygbv"#;
		let result = super::part_2(INPUT).unwrap();
		let expected = 103;
		assert_eq!(result, expected);
	}
}
