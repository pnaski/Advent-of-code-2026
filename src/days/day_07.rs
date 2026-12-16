use core::panic;
use std::{ collections::{ HashMap, HashSet, VecDeque }, println, vec };

use itertools::Itertools;

use crate::{ SolutionPart, days::day_07::RuleType::{ BETWEEN, FROM } };

fn get_between(line: &str) -> (&str, &str) {
    println!("BTWN {line}");
    line.split(' ')
        .filter(|s| *s != "is" && *s != "between" && *s != "and" && *s != "SHOVEL")
        .collect_tuple()
        .unwrap()
}

fn calc_between(p1: &(i64, i64), p2: &(i64, i64)) -> (i64, i64) {
    ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
}

fn inverse_between(p1: &(i64, i64), pm: &(i64, i64)) -> (i64, i64) {
    println!("{:?} {:?}", p1, pm);
    (2 * pm.0 - p1.0, 2 * pm.1 - p1.1)
}

#[derive(Debug, PartialEq)]
enum RuleType {
    BETWEEN,
    FROM,
}
#[derive(Debug)]
struct Rule<'a> {
    action: RuleType,
    main: &'a str,
    other_1: &'a str,
    other_2: &'a str,
    value: (i64, i64),
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let mut shovel_intra_coords: (&str, &str) = ("", "");
    let mut points: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut pending_rules: VecDeque<Rule> = VecDeque::new();

    for line in input.lines() {
        if line.len() == 0 {
            continue;
        }
        if line.starts_with("SHOVEL") {
            shovel_intra_coords = get_between(line);
            println!("{:?}", shovel_intra_coords);
        } else {
            //
            if line.contains("at") {
                let key = line.split(' ').rev().last().unwrap();
                let (x_str, y_str): (&str, &str) = line
                    .split(' ')
                    .last()
                    .unwrap()
                    .split(',')
                    .collect_tuple()
                    .unwrap();
                let (x, y): (i64, i64) = (x_str.parse().unwrap(), y_str.parse().unwrap());
                points.insert(key, (x, y));
                println!("{key}: {x} {y}");
            } else if line.contains("from") {
                pending_rules.push_back(Rule {
                    action: FROM,
                    main: line.split(' ').rev().last().unwrap(),
                    other_1: line.split(' ').last().unwrap(),
                    other_2: "",
                    value: line
                        .split(' ')
                        .filter(|s| s.contains(','))
                        .last()
                        .unwrap()
                        .split(',')
                        .map(|s| s.parse::<i64>().unwrap())
                        .collect_tuple()
                        .unwrap(),
                });
            } else if line.contains("is between") {
                pending_rules.push_back(Rule {
                    action: BETWEEN,
                    main: line.split(' ').rev().last().unwrap(),
                    other_1: line.split(' ').last().unwrap(),
                    other_2: line.split(' ').rev().nth(2).unwrap(),
                    value: (0, 0),
                });
                // let (str_1, str_2) = get_between(line);
            } else {
                panic!("Cannot handle line {line}");
            }
        }
    }

    while let Some(cur_rule) = pending_rules.pop_front() {
        // println!("{:?}", points);
        if
            points.contains_key(&shovel_intra_coords.0) &&
            points.contains_key(&shovel_intra_coords.1)
        {
            let shovel_location = calc_between(
                points.get(&shovel_intra_coords.0).unwrap(),
                points.get(&shovel_intra_coords.1).unwrap()
            );
            // println!("{:?}", points);
            // println!("{:?}", points.get("X").unwrap());
            // println!("SHOVEL IS AT {:?}", shovel_location);

            // return Ok(0);
        }
        if cur_rule.action == BETWEEN {
            println!(
                "BTWN {:?} {} {} {}",
                cur_rule,
                points.contains_key(&cur_rule.main),
                points.contains_key(&cur_rule.other_1),
                points.contains_key(&cur_rule.other_2)
            );
            if points.contains_key(&cur_rule.other_1) {
                let coords_other_1 = points.get(&cur_rule.other_1).unwrap();
                if points.contains_key(&cur_rule.other_2) {
                    let coords_other_2 = points.get(&cur_rule.other_2).unwrap();
                    points.insert(cur_rule.main, calc_between(coords_other_1, coords_other_2));
                    continue;
                } else if points.contains_key(&cur_rule.main) {
                    let coords_main = points.get(&cur_rule.main).unwrap();
                    points.insert(&cur_rule.other_2, inverse_between(coords_other_1, coords_main));
                    continue;
                }
            } else if points.contains_key(&cur_rule.other_2) && points.contains_key(&cur_rule.main) {
                let coords_other_2 = points.get(&cur_rule.other_2).unwrap();
                let coords_main = points.get(&cur_rule.main).unwrap();
                points.insert(&cur_rule.other_1, inverse_between(coords_other_2, coords_main));
                continue;
            }
        } else if cur_rule.action == FROM {
            println!(
                "FROM {:?} {} {}",
                cur_rule,
                points.contains_key(&cur_rule.other_1),
                points.contains_key(&cur_rule.main)
            );
            if points.contains_key(&cur_rule.other_1) {
                let coords_other = points.get(&cur_rule.other_1).unwrap();
                points.insert(cur_rule.main, (
                    coords_other.0 + cur_rule.value.0,
                    coords_other.1 + cur_rule.value.1,
                ));
                continue;
            } else if points.contains_key(&cur_rule.main) {
                let coords_main = points.get(&cur_rule.main).unwrap();
                points.insert(&cur_rule.other_1, (
                    coords_main.0 - cur_rule.value.0,
                    coords_main.1 - cur_rule.value.1,
                ));
                continue;
            }
        } else {
            panic!("Did not expect to get here with this action {:?}", cur_rule.action);
        }

        pending_rules.push_back(cur_rule);
    }

    Ok(0)
}

const COEFFICIENT_EPSILON: f64 = 1e-10;
const VALUE_EPSILON: f64 = 1e-6;

fn gaussian_reduce(
    coeffs: &mut [Vec<f64>],
    values: &mut [(f64, f64)]
) -> Result<Vec<Option<usize>>, &'static str> {
    if coeffs.len() != values.len() {
        return Err("Equation and value row counts do not match");
    }

    let variable_count = coeffs.first().map_or(0, Vec::len);
    if coeffs.iter().any(|row| row.len() != variable_count) {
        return Err("Coefficient rows have inconsistent lengths");
    }

    let equation_count = coeffs.len();
    let mut pivot_rows = vec![None; variable_count];
    let mut pivot_row = 0;

    for column in 0..variable_count {
        if pivot_row == equation_count {
            break;
        }

        let Some(best_pivot) = (pivot_row..equation_count).max_by(|left, right| {
            coeffs[*left][column].abs().total_cmp(&coeffs[*right][column].abs())
        }) else {
            break;
        };
        if coeffs[best_pivot][column].abs() <= COEFFICIENT_EPSILON {
            continue;
        }

        coeffs.swap(pivot_row, best_pivot);
        values.swap(pivot_row, best_pivot);

        let pivot = coeffs[pivot_row][column];
        for coefficient in &mut coeffs[pivot_row] {
            *coefficient /= pivot;
        }
        values[pivot_row].0 /= pivot;
        values[pivot_row].1 /= pivot;

        let pivot_coefficients = coeffs[pivot_row].clone();
        let pivot_values = values[pivot_row];
        for row in 0..equation_count {
            if row == pivot_row {
                continue;
            }

            let factor = coeffs[row][column];
            if factor.abs() <= COEFFICIENT_EPSILON {
                coeffs[row][column] = 0.0;
                continue;
            }

            for (coefficient, pivot_coefficient) in coeffs[row]
                .iter_mut()
                .zip(&pivot_coefficients) {
                *coefficient -= factor * pivot_coefficient;
            }
            coeffs[row][column] = 0.0;
            values[row].0 -= factor * pivot_values.0;
            values[row].1 -= factor * pivot_values.1;
        }

        pivot_rows[column] = Some(pivot_row);
        pivot_row += 1;
    }

    for (row, value) in coeffs.iter().zip(values.iter()) {
        let all_zero = row.iter().all(|coefficient| { coefficient.abs() <= COEFFICIENT_EPSILON });
        if all_zero && (value.0.abs() > VALUE_EPSILON || value.1.abs() > VALUE_EPSILON) {
            return Err("The point rules are inconsistent");
        }
    }

    Ok(pivot_rows)
}

fn unique_variable_values(
    coeffs: &[Vec<f64>],
    values: &[(f64, f64)],
    pivot_rows: &[Option<usize>],
    column: usize
) -> Result<(f64, f64), &'static str> {
    let pivot_row = pivot_rows
        .get(column)
        .ok_or("Point column is out of range")?
        .ok_or("Point is underdetermined")?;

    let depends_on_free_variable = pivot_rows
        .iter()
        .enumerate()
        .any(|(free_column, pivot)| {
            pivot.is_none() && coeffs[pivot_row][free_column].abs() > COEFFICIENT_EPSILON
        });
    if depends_on_free_variable {
        return Err("Point is underdetermined");
    }

    Ok(values[pivot_row])
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let mut points_indices: HashMap<&str, usize> = HashMap::new();
    let mut points: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut unique_points: HashSet<&str> = HashSet::new();
    let mut pending_rules: VecDeque<Rule> = VecDeque::new();
    let mut coeffs: Vec<Vec<f64>> = Vec::new();
    let mut values: Vec<(f64, f64)> = Vec::new();

    for line in input.lines() {
        if line.len() == 0 {
            continue;
        }
        if line.contains("at") {
            let key = line.split(' ').rev().last().unwrap();
            let (x_str, y_str): (&str, &str) = line
                .split(' ')
                .last()
                .unwrap()
                .split(',')
                .collect_tuple()
                .unwrap();
            let (x, y): (i64, i64) = (x_str.parse().unwrap(), y_str.parse().unwrap());
            points.insert(key, (x, y));
            unique_points.insert(key);
        } else if line.contains("from") {
            pending_rules.push_back(Rule {
                action: FROM,
                main: line.split(' ').rev().last().unwrap(),
                other_1: line.split(' ').last().unwrap(),
                other_2: "",
                value: line
                    .split(' ')
                    .filter(|s| s.contains(','))
                    .last()
                    .unwrap()
                    .split(',')
                    .map(|s| s.parse::<i64>().unwrap())
                    .collect_tuple()
                    .unwrap(),
            });
            unique_points.insert(line.split(' ').rev().last().unwrap());
            unique_points.insert(line.split(' ').last().unwrap());
        } else if line.contains("is between") {
            pending_rules.push_back(Rule {
                action: BETWEEN,
                main: line.split(' ').rev().last().unwrap(),
                other_1: line.split(' ').last().unwrap(),
                other_2: line.split(' ').rev().nth(2).unwrap(),
                value: (0, 0),
            });
            unique_points.insert(line.split(' ').rev().last().unwrap());
            unique_points.insert(line.split(' ').last().unwrap());
            unique_points.insert(line.split(' ').rev().nth(2).unwrap());
            // let (str_1, str_2) = get_between(line);
        } else {
            panic!("Cannot handle line {line}");
        }
    }

    for _ in 0..pending_rules.len() + points.len() {
        coeffs.push(vec![0.0; unique_points.len()]);
        values.push((0.0, 0.0));
    }
    let mut var_indexer = 0;
    let mut row_indexer = 0;
    for (key, coords) in points {
        coeffs[row_indexer][var_indexer] = 1.0;
        points_indices.insert(key, var_indexer);
        values[row_indexer] = (coords.0 as f64, coords.1 as f64);
        row_indexer += 1;
        var_indexer += 1;
    }
    for rule in pending_rules {
        for s in vec![rule.main, rule.other_1, rule.other_2].into_iter() {
            if s.len() == 0 {
                continue;
            }
            if !points_indices.contains_key(s) {
                points_indices.insert(s, var_indexer);
                var_indexer += 1;
            }
        }
        match rule.action {
            BETWEEN => {
                coeffs[row_indexer][*points_indices.get(rule.main).unwrap()] -= 2.0;
                coeffs[row_indexer][*points_indices.get(rule.other_1).unwrap()] += 1.0;
                coeffs[row_indexer][*points_indices.get(rule.other_2).unwrap()] += 1.0;
            }

            FROM => {
                coeffs[row_indexer][*points_indices.get(rule.main).unwrap()] += 1.0;
                coeffs[row_indexer][*points_indices.get(rule.other_1).unwrap()] -= 1.0;
                values[row_indexer] = (rule.value.0 as f64, rule.value.1 as f64);
            }
        }
        row_indexer += 1;
    }

    let pivot_rows = gaussian_reduce(&mut coeffs, &mut values)?;
    let x_column = *points_indices.get("X").ok_or("Point X not found")?;
    let (x, y) = unique_variable_values(&coeffs, &values, &pivot_rows, x_column)?;
    println!("X is at ({x}, {y})");

    Ok(0)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
