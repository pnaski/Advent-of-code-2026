use std::println;

use crate::SolutionPart;

fn repeats_with_wildcards(pattern: &[u8], rest: &[u8]) -> bool {
    if pattern.is_empty() || rest.is_empty() {
        return false;
    }

    let mut locked: Vec<Option<u8>> = pattern
        .iter()
        .map(|&byte| if byte == b'?' { None } else { Some(byte) })
        .collect();

    rest.chunks(pattern.len()).all(|chunk| {
        chunk
            .iter()
            .zip(locked.iter_mut())
            .all(|(&byte, slot)| {
                if byte == b'?' {
                    true
                } else if let Some(locked_byte) = *slot {
                    byte == locked_byte
                } else {
                    *slot = Some(byte);
                    true
                }
            })
    })
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let mut ret = 0;

    for line in input.lines() {
        if
            line
                .chars()
                .into_iter()
                .all(|c| c == '?')
        {
            ret += 1;
            continue;
        }
        if
            line
                .chars()
                .into_iter()
                .filter(|c| *c == '?')
                .count() == line.len() - 1
        {
            ret += 1;
            continue;
        }
        let mut smallest_ret = line.len() as u64;
        for i in 1..line.len() {
            let substr = &line[0..i];

            let the_rest = &line[i..];

            let matches = repeats_with_wildcards(substr.as_bytes(), the_rest.as_bytes());
            if matches {
                smallest_ret = substr.len() as u64;
                break;
            }
        }
        ret += smallest_ret;
    }
    Ok(ret)
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let mut ret = 0;
    let fixed_input = input.replace('\n', "");
    return solve_1(&fixed_input);
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
