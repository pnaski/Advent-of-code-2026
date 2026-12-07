use crate::{
    SolutionPart,
    days::day_05::OperationType::{ APPEND, ASSIGN, BKSP, DIVIDE, MULTIPLY, OCT },
};
use std::{ collections::HashSet, println };
use itertools::Itertools;

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
enum OperationType {
    APPEND,
    MULTIPLY,
    DIVIDE,
    ASSIGN,
    OCT,
    BKSP,
}

#[derive(Debug, Clone, Copy)]
struct Operation {
    op_type: OperationType,
    val1: u64,
    val2: u64,
}

fn load_input(input: &String) -> Vec<Operation> {
    let mut ops = Vec::new();

    for button in input.split(' ') {
        let inner_str = button.replace("[", "").replace("]", "");
        if inner_str == "oct" {
            ops.push(Operation { op_type: OCT, val1: 0, val2: 0 });
        } else if inner_str == "bksp" {
            ops.push(Operation { op_type: BKSP, val1: 0, val2: 0 });
        } else if inner_str.contains("*") {
            ops.push(Operation {
                op_type: MULTIPLY,
                val1: inner_str.chars().last().unwrap().to_digit(10).unwrap() as u64,
                val2: 0,
            });
        } else if inner_str.contains("/") {
            ops.push(Operation {
                op_type: DIVIDE,
                val1: inner_str.chars().last().unwrap().to_digit(10).unwrap() as u64,
                val2: 0,
            });
        } else if inner_str.contains("->") {
            ops.push(Operation {
                op_type: ASSIGN,
                val1: inner_str.chars().next().unwrap().to_digit(10).unwrap() as u64,
                val2: inner_str.chars().last().unwrap().to_digit(10).unwrap() as u64,
            });
        } else {
            ops.push(Operation {
                op_type: APPEND,
                val1: inner_str.chars().next().unwrap().to_digit(10).unwrap() as u64,
                val2: 0,
            });
        }
    }

    ops
}

fn apply_op(op: &Operation, value: u64, digits_limit: usize) -> u64 {
    let mut cur_val = value;
    let mut cur_str = value.to_string();
    match op.op_type {
        APPEND => {
            cur_str.push(char::from_digit(op.val1 as u32, 10).unwrap());
            cur_val = cur_str.parse::<u64>().unwrap();
        }
        MULTIPLY => {
            cur_val *= op.val1;
            cur_str = cur_val.to_string();
        }
        DIVIDE => {
            cur_val /= op.val1;
            cur_str = cur_val.to_string();
        }
        ASSIGN => {
            cur_str = cur_str.replace(&op.val1.to_string(), &op.val2.to_string());
            cur_val = cur_str.parse::<u64>().unwrap();
        }
        OCT => {
            cur_str = format!("{:o}", cur_val).to_owned();
            cur_val = cur_str.parse::<u64>().unwrap();
            cur_str = cur_val.to_string();
        }
        BKSP => {
            cur_str.pop();
            if cur_str.is_empty() {
                cur_str = "0".to_owned();
            }
            cur_val = cur_str.parse::<u64>().unwrap();
        }
    }
    if digits_limit != 0 && cur_str.len() > digits_limit {
        return value;
    }
    return cur_val;
}

fn out_value(ops: &Vec<Operation>) -> u64 {
    let mut cur_val: u64 = 0;
    for op in ops {
        cur_val = apply_op(op, cur_val, 0);
    }
    cur_val
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let mut numbers_discovered: HashSet<u64> = HashSet::new();
    let ops = load_input(input);

    let mut full_combinatory: Vec<Vec<Vec<Operation>>> = Vec::new();

    for i in 1..4 {
        let mut drop_index: Vec<usize> = Vec::new();
        let mut combined: Vec<Vec<Operation>> = (0..i)
            .map(|_| ops.iter().copied())
            .multi_cartesian_product()
            .collect();

        for (index, perm) in combined.clone().iter().enumerate().rev() {
            if perm[0].op_type != APPEND && perm[0].op_type != ASSIGN {
                drop_index.push(index);
            }
        }
        for index in drop_index {
            combined.remove(index);
        }
        full_combinatory.push(combined);
    }
    let mut count = 0;

    for combinatory in full_combinatory {
        for ops in combinatory {
            if numbers_discovered.insert(out_value(&ops)) {
                count += 1;
            }
        }
    }
    println!("COUNT IS {count}");
    Ok(
        numbers_discovered
            .iter()
            .map(|&number| u64::from(number))
            .sum()
    )
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let ops = load_input(input);
    let mut numbers_discovered: HashSet<u64> = HashSet::new();
    let mut visited = HashSet::from([0]);
    let mut pending = vec![0];

    while let Some(value) = pending.pop() {
        for op in &ops {
            let new_val = apply_op(op, value, 4);
            numbers_discovered.insert(new_val);
            if visited.insert(new_val) {
                pending.push(new_val);
            }
        }
    }

    Ok(
        numbers_discovered
            .iter()
            .map(|&number| u64::from(number))
            .sum()
    )
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
