use std::println;

use crate::SolutionPart;

fn load_input(input: &String) -> (Vec<Vec<bool>>, usize) {
    let mut ret = Vec::new();
    let width: usize = input.lines().next().unwrap().trim().len();
    ret.push(Vec::new());
    let mut index = 0;
    let mut counter = 0;

    for c in input.trim().chars() {
        counter += 1;
        ret[index].push(match c {
            '.' => false,
            '#' => true,
            _ => {
                counter -= 1;
                continue;
            }
        });
        if counter == width {
            if ret.len() < width {
                ret.push(Vec::new());
            }
            index += 1;
            counter = 0;
        }
    }
    // println!("{width}");
    // println!("{:?}", ret);
    (ret, width)
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let (points, width) = load_input(input);

    let mut ret = 0;
    for x in 0..width {
        for y in 0..width {
            let point = points[y][x];
            if !point {
                continue;
            }
            for size in 1..width {
                if x + size >= width || y + size >= width {
                    continue;
                }
                if points[y + size][x + size] && points[y][x + size] && points[y + size][x] {
                    ret += 1;
                }
            }
        }
    }
    Ok(ret)
}

fn rotate_point() {}
fn in_bounds(x: i32, y: i32, width: usize) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    if x >= (width as i32) || y >= (width as i32) {
        return false;
    }
    return true;
}

fn print_match(square: &Vec<(i32, i32)>, width: usize) {
    for y in 0..width {
        for x in 0..width {
            print!("{}", match
                square.iter().any(|sq_point| sq_point.0 == (x as i32) && sq_point.1 == (y as i32))
            {
                false => { '.' }
                true => { '#' }
            });
        }
        println!("");
    }
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let (points, width) = load_input(input);
    let mut sq_cache: Vec<Vec<(i32, i32)>> = Vec::new();

    let mut ret = 0;
    for x in 0..width {
        for y in 0..width {
            let point = points[y][x];
            if !point {
                continue;
            }
            for size in 1..width {
                if
                    in_bounds((x + size) as i32, (y + size) as i32, width) &&
                    points[y + size][x + size] &&
                    points[y][x + size] &&
                    points[y + size][x]
                {
                    ret += 1;
                }

                // rot_downwards
                for rot_size in ((size as i32) + 1) * -1..(size as i32) + 1 {
                    if rot_size == 0 {
                        continue;
                    }
                    // if !in_bounds((x + size), ( y - rot_size), width)
                    let mut sq_points: Vec<(i32, i32)> = Vec::new();
                    let multiplier: i32 = if rot_size < 0 { -1 } else { 1 };
                    //0
                    sq_points.push((x as i32, y as i32));
                    //1
                    sq_points.push((
                        (sq_points[0].0 as i32) + (size as i32),
                        (sq_points[0].1 as i32) + (rot_size as i32),
                    ));
                    //2
                    sq_points.push((
                        sq_points[1].0 - multiplier * (rot_size as i32),
                        sq_points[1].1 + multiplier * (size as i32),
                    ));
                    //3
                    sq_points.push((
                        sq_points[2].0 - (size as i32),
                        sq_points[2].1 - (rot_size as i32),
                    ));
                    let mut failed = false;
                    for sq_point in &sq_points {
                        if !in_bounds(sq_point.0, sq_point.1, width) {
                            failed = true;
                            break;
                        }
                        if !points[sq_point.1 as usize][sq_point.0 as usize] {
                            failed = true;
                            break;
                        }
                    }
                    if failed {
                        continue;
                    }
                    let mut skip = false;
                    for sq_cached in &sq_cache {
                        let mut hit = false;
                        for cached_pt in sq_cached {
                            if !sq_points.iter().any(|p| p.0 == cached_pt.0 && p.1 == cached_pt.1) {
                                hit = true;
                            }
                        }
                        if !hit {
                            skip = true;
                            break;
                        }
                    }
                    if skip {
                        continue;
                    }
                    // println!(" Got match, {:?}-------------------", sq_points);
                    // print_match(&sq_points, width);
                    // println!("--------------------------------------");
                    sq_cache.push(sq_points.clone());
                    ret += 1;
                }
            }
        }
    }
    Ok(ret)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
