fn main() {
	let input = std::fs::read_to_string("inputs/day_3.txt").unwrap();
	println!("Part 1: {}", part_1(&input).unwrap());
	println!("Part 2: {}", part_2(&input).unwrap());
}

fn part_1(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
	let mut map: Vec<Vec<u8>> = Vec::new();

	for line in input.lines() {
		map.push(line.bytes().collect());
	}

	let (width, height) = (map[0].len(), map.len());

	let mut squares = 0;

	for j in 0..height {
		for i in 0..width {
			if map[j][i] != b'#' {
				continue;
			}

			for (jj, ii) in ((j + 1)..height).zip((i + 1)..width) {
				if map[jj][ii] == b'#' && map[j][ii] == b'#' && map[jj][i] == b'#' {
					squares += 1;
				}
			}
		}
	}

	Ok(squares)
}

fn part_2(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
	let mut map: Vec<Vec<u8>> = Vec::new();

	for line in input.lines() {
		map.push(line.bytes().collect());
	}

	let (width, height) = (map[0].len(), map.len());

	let mut squares = 0;

	for j in 0..height {
		for i in 0..width {
			if map[j][i] != b'#' {
				continue;
			}

			for jj in j..height {
				for ii in (i + 1)..width {
					if (jj == j && ii == i) || map[jj][ii] != b'#' {
						continue;
					}

					let dj = jj as isize - j as isize;
					let di = ii as isize - i as isize;
					let Some(x3_j) = jj.checked_add_signed(di) else {
						continue;
					};
					let Some(x3_i) = ii.checked_sub_signed(dj) else {
						continue;
					};
					if x3_j >= height || x3_i >= width {
						continue;
					}

					let Some(x4_j) = j.checked_add_signed(di) else {
						continue;
					};
					let Some(x4_i) = i.checked_sub_signed(dj) else {
						continue;
					};
					if x4_j >= height || x4_i >= width {
						continue;
					}

					if map[x3_j][x3_i] == b'#' && map[x4_j][x4_i] == b'#' {
						squares += 1;
					}
				}
			}
		}
	}

	Ok(squares)
}

#[cfg(test)]
mod tests {
	const INPUT_1: &str = "\
#...#
.....
.....
.....
#...#
";

	const INPUT_2: &str = "\
.#..#
.....
.....
.#..#
.....
";
	const INPUT_3: &str = "\
.....
.....
.##..
.##..
.....
";
	const INPUT_4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
	const INPUT_5: &str = "\
#..#
.##.
.##.
#..#
";
	const INPUT_6: &str = "\
#...#
.....
..#.#
.....
#.#.#
";
	const INPUT_7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
	const INPUT_8: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

	const INPUT_9: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

	const INPUT_10: &str = "\
#####
#####
#####
#####
#####
";

	const PART_2_INPUT_2: &str = "\
.#...
....#
.....
#....
...#.
";

	const PART_2_INPUT_3: &str = "\
..#..
.....
#...#
.....
..#..
";

	const PART_2_INPUT_4: &str = "\
....#..
.......
#......
.......
......#
.......
..#....
";

	const PART_2_INPUT_5: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

	const PART_2_INPUT_6: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

	const PART_2_INPUT_7: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

	const PART_2_INPUT_8: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

	#[test]
	fn part_1_t_1() {
		let result = super::part_1(INPUT_1).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_2() {
		let result = super::part_1(INPUT_2).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_3() {
		let result = super::part_1(INPUT_3).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_4() {
		let result = super::part_1(INPUT_4).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_5() {
		let result = super::part_1(INPUT_5).unwrap();
		let expected = 2;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_6() {
		let result = super::part_1(INPUT_6).unwrap();
		let expected = 2;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_7() {
		let result = super::part_1(INPUT_7).unwrap();
		let expected = 2;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_8() {
		let result = super::part_1(INPUT_8).unwrap();
		let expected = 2;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_9() {
		let result = super::part_1(INPUT_9).unwrap();
		let expected = 5;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_1_t_10() {
		let result = super::part_1(INPUT_10).unwrap();
		let expected = 30;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_1() {
		let result = super::part_2(INPUT_1).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_2() {
		let result = super::part_2(PART_2_INPUT_2).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_3() {
		let result = super::part_2(PART_2_INPUT_3).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_4() {
		let result = super::part_2(PART_2_INPUT_4).unwrap();
		let expected = 1;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_5() {
		let result = super::part_2(PART_2_INPUT_5).unwrap();
		let expected = 6;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_6() {
		let result = super::part_2(PART_2_INPUT_6).unwrap();
		let expected = 6;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_7() {
		let result = super::part_2(PART_2_INPUT_7).unwrap();
		let expected = 5;
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t_8() {
		let result = super::part_2(PART_2_INPUT_8).unwrap();
		let expected = 196;
		assert_eq!(result, expected);
	}
}
