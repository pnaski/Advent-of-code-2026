use crate::SolutionPart;
use std::collections::{ HashMap, HashSet, VecDeque };

#[derive(Debug)]
struct Node {
    edges_count: usize,
    connected_nodes: Vec<u32>,
}

fn load_input(input: &String) -> (HashMap<usize, Vec<u32>>, HashMap<u32, Node>) {
    let mut nodes_by_edges: HashMap<usize, Vec<u32>> = HashMap::new();
    let mut nodes = HashMap::new();
    for line in input.lines() {
        let parts: Vec<&str> = line.split('-').collect();
        let left_id = parts[0].parse::<u32>().unwrap();
        let right: Vec<&str> = parts[1].split(',').collect();
        for id_str in right {
            let right_id = id_str.parse::<u32>().unwrap();
            if !nodes.contains_key(&right_id) {
                nodes.insert(right_id, Node { edges_count: 1, connected_nodes: vec![left_id] });
            } else {
                if let Some(node) = nodes.get_mut(&right_id) {
                    node.edges_count += 1;
                    node.connected_nodes.push(left_id);
                }
            }
            if !nodes.contains_key(&left_id) {
                nodes.insert(left_id, Node { edges_count: 1, connected_nodes: vec![right_id] });
            } else {
                if let Some(node) = nodes.get_mut(&left_id) {
                    node.edges_count += 1;
                    node.connected_nodes.push(right_id);
                }
            }
        }
    }

    for (id, node) in &nodes {
        if let Some(count) = nodes_by_edges.get_mut(&node.edges_count) {
            count.push(*id);
        } else {
            nodes_by_edges.insert(node.edges_count, vec![*id]);
        }
    }

    (nodes_by_edges, nodes)
}

fn solve_1(input: &String) -> Result<u64, &'static str> {
    let (nodes_by_edges, nodes) = load_input(input);
    // println!("{:#?}", nodes_by_edges);
    let mut visited: HashSet<u32> = HashSet::new();
    let mut visit_queue = VecDeque::from(nodes_by_edges.get(&2).unwrap().clone());
    let mut most_recent: u32 = 0;
    let mut grid: Vec<Vec<u32>> = Vec::new();
    let width = nodes.len().isqrt();

    for _ in 0..width {
        grid.push(vec![0;width]);
    }
    while let Some(id) = visit_queue.pop_front() {
        if !visited.insert(id) {
            continue;
        }
        most_recent = id;
        if let Some(node) = nodes.get(&id) {
            for new_node in &node.connected_nodes {
                if !visited.contains(&new_node) {
                    visit_queue.push_back(*new_node);
                }
            }
        }
    }

    println!("{}", most_recent);

    Ok(most_recent as u64)
}

fn graph_distances(
    start: u32,
    nodes: &HashMap<u32, Node>
) -> Result<HashMap<u32, usize>, &'static str> {
    if !nodes.contains_key(&start) {
        return Err("Corner node not found");
    }

    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(id) = queue.pop_front() {
        let distance = distances[&id];
        for neighbor in &nodes[&id].connected_nodes {
            if !nodes.contains_key(neighbor) {
                return Err("Input references an unknown node");
            }
            if !distances.contains_key(neighbor) {
                distances.insert(*neighbor, distance + 1);
                queue.push_back(*neighbor);
            }
        }
    }

    Ok(distances)
}

fn reconstruct_grid(
    width: usize,
    corners: &[u32],
    nodes: &HashMap<u32, Node>
) -> Result<(Vec<Vec<u32>>, HashMap<u32, (usize, usize)>), &'static str> {
    if width == 0 || corners.len() != 4 {
        return Err("Expected a square grid with four corners");
    }

    let first_corner = *corners.iter().min().ok_or("Input has no corners")?;
    let first_distances = graph_distances(first_corner, nodes)?;
    let side_length = width - 1;
    let second_corner = corners
        .iter()
        .copied()
        .filter(|corner| first_distances.get(corner) == Some(&side_length))
        .min()
        .ok_or("Could not find an adjacent corner")?;
    let second_distances = graph_distances(second_corner, nodes)?;

    let mut grid = vec![vec![None; width]; width];
    let mut coordinates = HashMap::new();
    for id in nodes.keys() {
        let first_distance = *first_distances.get(id).ok_or("Input graph is disconnected")?;
        let second_distance = *second_distances.get(id).ok_or("Input graph is disconnected")?;
        let x_numerator = first_distance
            .checked_add(side_length)
            .and_then(|value| value.checked_sub(second_distance))
            .ok_or("Graph distances do not fit a square grid")?;
        if x_numerator % 2 != 0 {
            return Err("Graph distances do not yield integer coordinates");
        }

        let x = x_numerator / 2;
        let y = first_distance.checked_sub(x).ok_or("Graph distances do not fit a square grid")?;
        if x >= width || y >= width {
            return Err("Graph node falls outside the square grid");
        }
        if grid[y][x].replace(*id).is_some() {
            return Err("Multiple graph nodes map to the same grid cell");
        }
        coordinates.insert(*id, (x, y));
    }

    for (id, node) in nodes {
        let (x, y) = coordinates[id];
        for neighbor in &node.connected_nodes {
            let (neighbor_x, neighbor_y) = coordinates
                .get(neighbor)
                .ok_or("Input references an unknown node")?;
            if x.abs_diff(*neighbor_x) + y.abs_diff(*neighbor_y) != 1 {
                return Err("Input edge does not connect adjacent grid cells");
            }
        }
        for (neighbor_x, neighbor_y) in [
            (x.checked_sub(1), Some(y)),
            (x.checked_add(1), Some(y)),
            (Some(x), y.checked_sub(1)),
            (Some(x), y.checked_add(1)),
        ] {
            if let (Some(neighbor_x), Some(neighbor_y)) = (neighbor_x, neighbor_y) {
                if neighbor_x < width && neighbor_y < width {
                    let neighbor_id = grid[neighbor_y][neighbor_x].ok_or(
                        "Grid cell was not assigned"
                    )?;
                    if !node.connected_nodes.contains(&neighbor_id) {
                        return Err("Adjacent grid cells are missing an input edge");
                    }
                }
            }
        }
    }

    let grid = grid
        .into_iter()
        .map(|row| row.into_iter().collect::<Option<Vec<_>>>().ok_or("Grid cell was not assigned"))
        .collect::<Result<Vec<Vec<u32>>, _>>()?;

    Ok((grid, coordinates))
}

fn cast_grid_coordinate(
    coordinate: (usize, usize),
    anchors: [((usize, usize), (i64, i64)); 3]
) -> Result<(i64, i64), &'static str> {
    let transforms = [
        (1, 0, 0, 1),
        (0, -1, 1, 0),
        (-1, 0, 0, -1),
        (0, 1, -1, 0),
        (-1, 0, 0, 1),
        (1, 0, 0, -1),
        (0, 1, 1, 0),
        (0, -1, -1, 0),
    ];

    for (a, b, c, d) in transforms {
        let transformed_anchors = anchors
            .iter()
            .map(|((x, y), _)| {
                let x = i64::try_from(*x).map_err(|_| "Grid coordinate is too large")?;
                let y = i64::try_from(*y).map_err(|_| "Grid coordinate is too large")?;
                Ok((a * x + b * y, c * x + d * y))
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        let (first_world_x, first_world_y) = anchors[0].1;
        let offset_x = first_world_x - transformed_anchors[0].0;
        let offset_y = first_world_y - transformed_anchors[0].1;
        let anchors_match = anchors
            .iter()
            .zip(&transformed_anchors)
            .all(|((_, (world_x, world_y)), (x, y))| {
                *world_x == x + offset_x && *world_y == y + offset_y
            });

        if anchors_match {
            let x = i64::try_from(coordinate.0).map_err(|_| "Grid coordinate is too large")?;
            let y = i64::try_from(coordinate.1).map_err(|_| "Grid coordinate is too large")?;
            return Ok((a * x + b * y + offset_x, c * x + d * y + offset_y));
        }
    }

    Err("Known coordinates do not match a rotated or reflected grid")
}

fn solve_2(input: &String) -> Result<u64, &'static str> {
    let (nodes_by_edges, nodes) = load_input(input);
    let width = nodes.len().isqrt();
    if width == 0 || width * width != nodes.len() {
        return Err("Input node count is not a square");
    }

    let corners = nodes_by_edges.get(&2).ok_or("Input has no degree-two corners")?;
    if corners.len() != 4 {
        return Err("Expected exactly four degree-two corners");
    }

    let mut visited = HashSet::new();
    let mut visit_queue = VecDeque::from(corners.clone());
    let mut most_recent = None;
    while let Some(id) = visit_queue.pop_front() {
        if !visited.insert(id) {
            continue;
        }
        most_recent = Some(id);
        if let Some(node) = nodes.get(&id) {
            for new_node in &node.connected_nodes {
                if !visited.contains(&new_node) {
                    visit_queue.push_back(*new_node);
                }
            }
        }
    }
    if visited.len() != nodes.len() {
        return Err("Input graph is disconnected");
    }

    let most_recent = most_recent.ok_or("Input graph has no center")?;
    let (_grid, node_coords) = reconstruct_grid(width, corners, &nodes)?;
    println!("1{:?}", node_coords.get(&1).unwrap());
    println!("2{:?}", node_coords.get(&2).unwrap());
    println!("3{:?}", node_coords.get(&3).unwrap());
    if let Some(target_coordinate) = node_coords.get(&2026) {
        let real_coordinate = cast_grid_coordinate(*target_coordinate, [
            (*node_coords.get(&1).ok_or("Node 1 not found")?, (47, 30)),
            (*node_coords.get(&2).ok_or("Node 2 not found")?, (29, 59)),
            (*node_coords.get(&3).ok_or("Node 3 not found")?, (56, 35)),
        ])?;
        println!("2026 real coordinate: {:?}", real_coordinate);
    }

    println!("{}", width / 2);
    Ok(most_recent as u64)
}

pub fn solve(input: &String, part: &SolutionPart) -> Result<u64, &'static str> {
    match part {
        SolutionPart::Part1 => solve_1(input),
        SolutionPart::Part2 => solve_2(input),
    }
}
