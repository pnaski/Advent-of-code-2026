use crate::SolutionPart;
use std::collections::HashMap;

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let numbers: Vec<u64> = input.lines().map(|x| x.parse::<u64>().unwrap()).collect();

    let mut map: HashMap<u64, usize> = HashMap::new();
    for number in numbers {
        *map.entry(number).or_default() += 1;
    }
    let mut val: u64 = 1;
    let mut counts: Vec<(u64, usize)> = Vec::new();

    for (number, count) in map.into_iter() {
        if counts.len() < 3 {
            counts.push((number, count));
        }
        counts.sort_by(|a, b| a.1.cmp(&b.1));
        if count > counts[0].1 {
            counts[0] = (number, count);
        }
    }
    for (number, _) in counts {
        val *= number;
    }
    Ok(val)
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let numbers: Vec<u64> = input.lines().map(|x| x.parse::<u64>().unwrap()).collect();

    let mut map: HashMap<u64, usize> = HashMap::new();
    for number in numbers {
        *map.entry(number).or_default() += 1;
    }
    let mut val: u64 = 1;
    let mut counts: Vec<(u64, usize)> = Vec::new();

    for (number, count) in map.into_iter() {
        if counts.len() < 3 {
            counts.push((number, count));
            continue;
        }
        counts.sort_by(|a, b| a.1.cmp(&b.1));
        if count < counts[2].1 {
            counts[2] = (number, count);
        }
    }
    for (number, _) in counts {
        val *= number;
    }
    Ok(val)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
