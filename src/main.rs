use advent_of_code_2026::SolutionPart;
use advent_of_code_2026::import_input;

fn load_input(day: u32, input_type: String) -> Result<String, &'static str> {
    let path = format!("inputs/day_{day}/{input_type}.txt");
    match std::fs::read_to_string(&path) {
        Ok(content) => Ok(content),
        Err(_) => {
            if input_type == "real" {
                match import_input(day) {
                    Ok(input) => {
                        match std::fs::write(path, &input) {
                            Err(_) => println!("Failed to save cached input"),
                            _ => {}
                        }
                        Ok(input)
                    }
                    Err(error) => Err(error),
                }
            } else {
                Err("Missing input file!")
            }
        }
    }
}
fn parse_args() -> Result<(u32, String, SolutionPart), String> {
    let mut day: u32 = 0;
    let mut input_type: String = String::from("");
    let mut solution_part = SolutionPart::Part1;
    let mut args = std::env::args().skip(1);
    while let Some(key) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| "key needs a value")
            .unwrap();
        if key == "--day" {
            day = value.parse::<u32>().unwrap();
        } else if key == "--input" {
            input_type = value;
        } else if key == "--part" {
            solution_part = match value.as_str() {
                "1" => SolutionPart::Part1,
                "2" => SolutionPart::Part2,
                _ => {
                    return Err(format!("unknown solution part: {value}"));
                }
            };
        }
    }

    Ok((day, input_type, solution_part))
}

//DAY_SOLVERS
fn select_day(
    day: u32
) -> Result<
    for<'a, 'b> fn(&'a String, &'b SolutionPart) -> Result<u64, &'static str>,
    &'static str
> {
    return Ok(match day {
        1 => advent_of_code_2026::days::day_01::solve,
        2 => advent_of_code_2026::days::day_02::solve,
        3 => advent_of_code_2026::days::day_03::solve,
        4 => advent_of_code_2026::days::day_04::solve,
        5 => advent_of_code_2026::days::day_05::solve,
        6 => advent_of_code_2026::days::day_06::solve,
        7 => advent_of_code_2026::days::day_07::solve,
        8 => advent_of_code_2026::days::day_08::solve,
        _ => {
            return Err("Did not find mathching day!");
        }
    });
}

fn main() {
    let (day, input, solution_part) = parse_args().unwrap();
    let input = load_input(day, input).unwrap();
    let solver = select_day(day).unwrap();
    let answer = solver(&input, &solution_part).unwrap();
    println!("Solution of day {day} part {} is {answer}", match solution_part {
        SolutionPart::Part1 => 1,
        SolutionPart::Part2 => 2,
    });
}
