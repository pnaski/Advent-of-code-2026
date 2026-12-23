use std::println;

use crate::SolutionPart;

struct Parameters<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

fn load_input(input: &String) -> Parameters {
    let mut ret: Parameters = Parameters { seed: "", start: 0, length: 0 };

    for line in input.lines() {
        if line.contains("Seed") {
            ret.seed = line.split(' ').last().unwrap();
        } else if line.contains("start:") {
            ret.start = line
                .split(' ')
                .last()
                .unwrap()
                .parse::<usize>()
                .expect("Should be a number!");
        } else if line.contains("length:") {
            ret.length = line
                .split(' ')
                .last()
                .unwrap()
                .parse::<usize>()
                .expect("Should be a number!");
        }
    }

    ret
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let params = load_input(input);
    let mut ever_expanding_str = params.seed.to_owned();
    let mut cnt = 0;

    while ever_expanding_str.len() < 14142137 {
        let sub_slice: String = ever_expanding_str[cnt..cnt + 1 + (if cnt == 0 { 0 } else { cnt })]
            .chars()
            .rev()
            .collect();
        ever_expanding_str.push_str(&sub_slice);
        cnt += 1;

        println!("{cnt}, {}", ever_expanding_str.len());
    }
    println!(
        "Solution: {}",
        &ever_expanding_str[params.start - 1..params.start - 1 + params.length]
    );
    Ok(0)
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let params = load_input(input);
    let start = params.start.checked_add(100000000000000).ok_or("Start index overflow")?;
    let zero_based_start = start.checked_sub(1).ok_or("Start index must be at least 1")?;
    let end = zero_based_start.checked_add(params.length).ok_or("End index overflow")?;
    let mut expected_len = params.seed.len();
    let mut src_cnt: usize = 0;
    println!("{end}");
    while expected_len < end {
        expected_len += src_cnt + 1;
        src_cnt += 1;
    }
    println!("{expected_len} {src_cnt}");

    let mut ever_expanding_str = params.seed.to_owned();
    let mut cnt = 0;

    while ever_expanding_str.len() < src_cnt * 2 {
        let sub_slice: String = ever_expanding_str[cnt..cnt + 1 + (if cnt == 0 { 0 } else { cnt })]
            .chars()
            .rev()
            .collect();
        ever_expanding_str.push_str(&sub_slice);
        cnt += 1;
    }
    println!("{cnt}, {}", ever_expanding_str.len());

    let i = src_cnt - 1;
    let block_start = params.seed.len() + (i * (i + 1)) / 2;
    let offset = zero_based_start - block_start;

    let source_end = 2 * i + 1 - offset; // exclusive
    let source_start = source_end - params.length;
    let result: String = ever_expanding_str[source_start..source_end].chars().rev().collect();
    println!("{result}");

    Ok(0)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
