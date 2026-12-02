use crate::SolutionPart;

fn solve_1(input: &String) -> Result<u64, &'static str> {
    Ok(0)
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    Ok(0)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
