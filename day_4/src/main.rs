fn main() {
	let input = std::fs::read_to_string("inputs/day_4.txt").unwrap();
	println!("Part 1: {}", part_1(&input).unwrap());
	println!("Part 2: {}", part_2(&input).unwrap());
}

fn part_1(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let mut sum_of_minimum_instructions = 0;

    for line in input.lines() {
        let bytes = line.as_bytes();
        sum_of_minimum_instructions += minimum_instructions(bytes);
    }

    Ok(sum_of_minimum_instructions)
}

fn minimum_instructions(b: &[u8]) -> i64 {
    'l: for instruction_count in 1.. {
        let mut instruction: Vec<u8> = b[0..instruction_count].to_vec();

        let mut idx = instruction_count;

        'w: while idx < b.len() {
            for b_idx in 0..instruction.len() {
                if idx + b_idx >= b.len() {
                    break 'w;
                }
                match instruction[b_idx] {
                    b'?' => {
                        match b[idx + b_idx] {
                            b'?' => (),
                            ins_b => {
                                instruction[b_idx] = ins_b;
                            }
                        }
                    }
                    ins_b => {
                        if ins_b != b[idx + b_idx] && b[idx + b_idx] != b'?' {
                            continue 'l;
                        }
                    }
                }
            }
            idx += instruction.len();
        }

        return instruction_count as i64;

    }
    todo!()
}

fn part_2(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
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
