use std::{collections::{HashMap, HashSet, VecDeque}, sync::Arc};

use itertools::Itertools;

fn main() {
	let input = std::fs::read_to_string("inputs/day_7.txt").unwrap();
	let part_1_ans = part_1(&input).unwrap();
	println!("Part 1: {},{}", part_1_ans.0, part_1_ans.1);
	let part_2_ans = part_2(&input).unwrap();
	println!("Part 2: {},{}", part_2_ans.0, part_2_ans.1);
}

fn part_1(input: &str) -> Result<(i64, i64), Box<dyn std::error::Error>> {
	let mut instructions = parse_instructions(input);
	let shovel_coord = find_by_name(&mut instructions, "SHOVEL");

	Ok(shovel_coord)
}

fn parse_instructions(input: &str) -> HashMap<String, Rule> {
	let mut instructions = HashMap::new();
	for line in input.lines() {
		let mut s = line.split(' ');
		let name = s.next().unwrap();
		assert_eq!("is", s.next().unwrap());
		let rule = match s.next().unwrap() {
			"at" => {
				let coord: (i64, i64) = s
					.next()
					.unwrap()
					.split(',')
					.map(|s| s.parse::<i64>().unwrap())
					.next_tuple()
					.unwrap();
				Rule::At { coord }
			}

			"between" => {
				let (name_1, _, name_2) = s.next_tuple().unwrap();
				Rule::Between(name_1.to_owned().into(), name_2.to_owned().into())
			}

			coords => {
				let delta = coords
					.split(',')
					.map(|s| s.parse::<i64>().unwrap())
					.next_tuple()
					.unwrap();
				assert_eq!("from", s.next().unwrap());
				let from = s.next().unwrap().to_owned().into();
				Rule::AtFrom { delta, from }
			}
		};
		instructions.insert(name.to_owned(), rule);
	}
	instructions
}

#[derive(Clone)]
enum Rule {
	At {
		coord: (i64, i64),
	},
	AtFrom {
		delta: (i64, i64),
		from: Arc<String>,
	},
	Between(Arc<String>, Arc<String>),
}

fn find_by_name(instructions: &mut HashMap<String, Rule>, name: &str) -> (i64, i64) {
	let Some(rule) = instructions.get(&*name).cloned() else {
		panic!("{name} not found");
	};
	match rule {
		Rule::At { coord } => coord,
		Rule::AtFrom { delta, from } => {
			let from_coord = find_by_name(instructions, &Arc::clone(&from));
			(from_coord.0 + delta.0, from_coord.1 + delta.1)
		}
		Rule::Between(name_1, name_2) => {
			let coord_1 = find_by_name(instructions, &Arc::clone(&name_1));
			let coord_2 = find_by_name(instructions, &Arc::clone(&name_2));
			let x = (coord_1.0 + coord_2.0) / 2;
			let y = (coord_1.1 + coord_2.1) / 2;
			(x, y)
		}
	}
}

fn part_2(input: &str) -> Result<(i64, i64), Box<dyn std::error::Error>> {
	let mut instructions = parse_instructions(input);
	let mut visited = HashSet::new();
	Ok(find_by_name_2(&mut instructions, "X", true, &mut visited))

	// let (name, rule) = instructions.iter().find(|(_, rule)| match rule {
	//     Rule::Between ( name_1, name_2 ) => name_1.as_str() == "X" || name_2.as_str() == "X",
	//     _ => false,
	// }).unwrap();
	// let (name, rule) = (name.clone(), rule.clone());
	// let name_2 = match rule {
	//     Rule::Between(name_1, name_2) => {
	//         if name_1.as_str() == "X" {
	//             name_2
	//         } else {
	//             name_1
	//         }
	//     }
	//     _=> panic!(),
	// };

	// let coord_2 = find_by_name(&mut instructions, &name_2);
	// let coord_1 = find_by_name(&mut instructions, &name);
	// let x = (coord_1.0 * 2) - coord_2.0;
	// let y = (coord_1.1 * 2) - coord_2.1;
}

fn find_by_name_2(
	instructions: &mut HashMap<String, Rule>,
	name: &str,
	look_inside: bool,
	visited: &mut HashSet<String>,
) -> (i64, i64) {
	println!("find {name} ({look_inside})");

	let mut queue = VecDeque::new();

	queue.push("X".to_string());
	visited.insert("X".to_string());

	while !queue.is_empty() {
	    let curr = queue.pop_front().unwrap();


	}


	// 	let Some(rule) = instructions.get(&*name).cloned() else {
	// 		let (r_name, rule) = instructions
	// 			.iter()
	// 			.find(|(_, rule)| match rule {
	// 				Rule::Between(name_1, name_2) => name_1.as_str() == name || name_2.as_str() == name,
	// 				_ => false,
	// 			})
	// 			.unwrap();
	// 		let (r_name, rule) = (r_name.clone(), rule.clone());
	// 		let name_2 = match rule {
	// 			Rule::Between(name_1, name_2) => {
	// 				if name_1.as_str() == name {
	// 					name_2
	// 				} else {
	// 					name_1
	// 				}
	// 			}
	// 			_ => panic!(),
	// 		};
	//
	// 		let coord_2 = find_by_name_2(instructions, &name_2, false);
	// 		let coord_1 = find_by_name_2(instructions, &r_name, true);
	// 		let x = (coord_1.0 * 2) - coord_2.0;
	// 		let y = (coord_1.1 * 2) - coord_2.1;
	// 		return (x, y);
	// 	};
	let rule = instructions.get(&*name).cloned().unwrap();
	match rule {
		Rule::At { coord } => coord,
		Rule::AtFrom { delta, from } => {
			let from_coord = find_by_name_2(instructions, &Arc::clone(&from), false);
			(from_coord.0 + delta.0, from_coord.1 + delta.1)
		}
		Rule::Between(name_1, name_2) => {
			let coord_1 = find_by_name_2(instructions, &Arc::clone(&name_1), false);
			let coord_2 = find_by_name_2(instructions, &Arc::clone(&name_2), false);
			let x = (coord_1.0 + coord_2.0) / 2;
			let y = (coord_1.1 + coord_2.1) / 2;
			(x, y)
		}
	}
}

#[cfg(test)]
mod tests {
	const INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

	#[test]
	fn part_1() {
		let result = super::part_1(INPUT).unwrap();
		let expected = (10185, 13797);
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2() {
		let result = super::part_2(INPUT).unwrap();
		let expected = 0;
		assert_eq!(result, expected);
	}
}
