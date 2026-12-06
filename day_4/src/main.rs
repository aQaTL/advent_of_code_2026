fn main() {
	let input = std::fs::read_to_string("inputs/day_4.txt").unwrap();
	println!("Part 1: {}", part_1(&input).unwrap());
	println!("Part 2: {}", part_2(&input).unwrap());
}

fn part_1(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
	Ok(input
		.lines()
		.map(|line| minimum_instructions(line.as_bytes()))
		.sum::<usize>())
}

fn minimum_instructions(b: &[u8]) -> usize {
	let mut instruction: Vec<u8> = Vec::with_capacity(b.len());
	'l: for instruction_count in 1.. {
		instruction.clear();
		instruction.extend_from_slice(&b[0..instruction_count]);

		for chunk in b[instruction_count..].chunks(instruction_count) {
			for (chunk_b, chunk_i) in chunk.into_iter().zip(&mut instruction) {
				match (*chunk_b, *chunk_i) {
					(b'?', b'?') => (),
					(_, b'?') => *chunk_i = *chunk_b,
					(_, _) => {
						if *chunk_i != *chunk_b && *chunk_b != b'?' {
							continue 'l;
						}
					}
				}
			}
		}

		return instruction_count;
	}
	unreachable!()
}

fn part_2(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
	Ok(part_1(&input.trim().replace('\n', ""))?)
}

#[cfg(test)]
mod tests {
	const INPUT: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

	#[test]
	fn part_1() {
		let result = super::part_1(INPUT).unwrap();
		let expected = 16;
		assert_eq!(result, expected);
	}

	const INPUT_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

	#[test]
	fn part_2() {
		let result = super::part_2(INPUT_2).unwrap();
		let expected = 16;
		assert_eq!(result, expected);
	}
}
