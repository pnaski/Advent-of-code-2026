use std::{ collections::HashMap, println };

use crate::SolutionPart;

fn color_to_index(c: &char) -> Result<u64, &'static str> {
    let ret = match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => {
            return Err("Number not matched");
        }
    };
    Ok(ret)
}

fn distance_diff(c: &char, current: u64) -> u64 {
    let target = match color_to_index(c) {
        Ok(val) => val,
        Err(_) => u64::MAX,
    };
    if target == u64::MAX {
        return 0;
    }
    if target == current {
        return 6;
    } else if target > current {
        return target - current;
    } else if target < current {
        return 6 - current + target;
    }
    return 0;
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let mut current: u64 = 0;
    let mut distance: u64 = 0;
    for c in input.chars().into_iter() {
        distance += distance_diff(&c, current);
        current = match color_to_index(&c) {
            Ok(val) => val,
            Err(_) => current,
        };
    }

    Ok(distance)
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let mut counts: Vec<u64> = Vec::new();
    let colors = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    let mut distance = 0;
    for color in &colors {
        counts.push(
            input
                .chars()
                .filter(|&x| x == *color)
                .count() as u64
        );
    }
    let mut current = 1000;
    for (index, count) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        if current != 1000 {
            let dist = distance_diff(&colors[index], current);
            distance += dist;
        }
        distance += if current == 0 { count * 6 } else { (count - 1) * 6 };
        current = match color_to_index(&colors[index]) {
            Ok(val) => val,
            Err(_) => current,
        };
    }
    Ok(distance)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
