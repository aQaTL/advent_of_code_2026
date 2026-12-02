/// EXAMPLE
///
/// cargo r -p aoc --day 1
#[derive(Debug)]
struct Args {
	day: u32,
	stages: Vec<String>,
}

const CREDENTIALS_FILE: &str = "credentials/credentials.file";

#[derive(Debug)]
struct Credentials {
	session_cookie: String,
	year: u32,
}

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

fn main() -> Result<()> {
	let mut args = pico_args::Arguments::from_env();
	let day: u32 = args.value_from_str("--day")?;
	let stages: Vec<String> = args
		.opt_value_from_str("--stages")?
		.map(|stages: String| stages.split(',').map(ToOwned::to_owned).collect())
		.unwrap_or_default();
	let args = Args { day, stages };

	let credentials = load_credentials()?;

	if args.stages.is_empty() {
		download_input_for_day(&args, &credentials)?;
		create_file_for_day(&args)?;
	} else {
		for stage in &args.stages {
			match stage.as_str() {
				"input" => download_input_for_day(&args, &credentials)?,
				"file" => create_file_for_day(&args)?,
				_ => return Err("allowed stages: [input,file]".into()),
			}
		}
	}

	Ok(())
}

fn download_input_for_day(args: &Args, credentials: &Credentials) -> Result<()> {
	let input_file_path = format!("inputs/day_{day}.txt", day = args.day);
	if std::fs::exists(&input_file_path)? {
		eprintln!("input ({input_file_path}) already downloaded");
		return Ok(());
	}

	let uri = format!(
		"https://adventofcode.com/{year}/day/{day}/input",
		year = credentials.year,
		day = args.day
	);
	let agent_config = ureq::Agent::config_builder()
		.tls_config(
			ureq::tls::TlsConfig::builder()
				.provider(ureq::tls::TlsProvider::NativeTls)
				.build(),
		)
		.build();
	let mut resp = ureq::Agent::new_with_config(agent_config)
		.get(uri)
		.header("Cookie", &credentials.session_cookie)
		.call()?;

	let body = resp.body_mut().read_to_string()?;
	std::fs::write(&input_file_path, &body)?;

	eprintln!("input ({input_file_path}) downloaded successfully");
	Ok(())
}

fn create_file_for_day(args: &Args) -> Result<()> {
	let file_file_path = format!("day_{day}/src/main.rs", day = args.day);
	if std::fs::exists(&file_file_path)? {
		eprintln!("file ({file_file_path}) already exists");
	}

	let exit_status = std::process::Command::new("cargo")
		.arg("new")
		.arg(format!("day_{day}", day = args.day))
		.spawn()?
		.wait()?;
	if !exit_status.success() {
		return Err("cargo failed".into());
	}

	let input_file_path = format!("inputs/day_{day}.txt", day = args.day);
	let file = format!(
		r##"
fn main() {{
	let input = std::fs::read_to_string("{}").unwrap();
	println!("Part 1: {{}}", part_1(&input).unwrap());
	println!("Part 2: {{}}", part_2(&input).unwrap());
}}

fn part_1(input: &str) -> Result<i64, Box<dyn std::error::Error>> {{

	todo!()
}}

fn part_2(input: &str) -> Result<i64, Box<dyn std::error::Error>> {{

	todo!()
}}

#[cfg(test)]
mod tests {{
	const INPUT: &str = r#"
"#;

	#[test]
	fn part_1() {{
		let result = super::part_1(INPUT).unwrap();
		let expected = 0;
		assert_eq!(result, expected);
	}}

	#[test]
	fn part_2() {{
		let result = super::part_2(INPUT).unwrap();
		let expected = 0;
		assert_eq!(result, expected);
	}}
}}
"##,
		input_file_path
	);

	std::fs::write(&file_file_path, &file)?;

	eprintln!("file ({file_file_path}) created successfully");
	Ok(())
}

fn load_credentials() -> Result<Credentials> {
	let cred_file_data = std::fs::read_to_string(CREDENTIALS_FILE)?;

	let mut session_cookie = None;
	let mut year = None;

	for l in cred_file_data.lines() {
		let Some(separator_idx) = l.bytes().position(|c| c == b'=') else {
			continue;
		};

		let key = &l[..separator_idx];
		let value = &l[(separator_idx + 1)..];

		match key {
			"session_cookie" => session_cookie = value.to_string().into(),
			"year" => year = value.parse::<u32>().map_err(|_| "invalid year")?.into(),
			_ => continue,
		}
	}

	Ok(Credentials {
		session_cookie: session_cookie.ok_or("credentials: session_cookie not found")?,
		year: year.ok_or("credentials: year not found")?,
	})
}
