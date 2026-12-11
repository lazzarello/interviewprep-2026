use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    let input = fs::read_to_string("src/input.txt").expect("cannot read file");
    // do we need to care about the unique values? I think so.
    // The number of unique inputs should be a perfect square

    let mut connections: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut results: Vec<HashMap<u64, usize>> = Vec::new();

    for line in input.lines() {
        let node = line.split_once('-').expect("invalid instruction");
        let node_id = node
            .0
            .parse::<u64>()
            .expect("can't convert string into number");
        let neighbors = node.1.split(',');
        for neighbor in neighbors {
            let id = neighbor.parse::<u64>().expect("invalid light ID");
            // build bi-directional connections in a HashMap
            connections.entry(node_id).or_default().push(id);
            connections.entry(id).or_default().push(node_id);
        }
    }

    // do something to lay out into a grid...ALGORITHM!
    for node in &connections {
        let neighbor_length = node.1.len();
        let id = node.0;
        // a corner has neighbors of length 2
        if neighbor_length == 2 {
            let mut distances: HashMap<u64, usize> = HashMap::from([(*id, 0)]);
            let mut visited: HashSet<u64> = HashSet::from([*id]);
            let mut current_layer: HashSet<u64> = HashSet::from([*id]);
            let mut distance = 0;
            // We know the corners now. Let's start exploring layers
            // current layer = {4}
            while !current_layer.is_empty() {
                let mut next_layer: HashSet<u64> = HashSet::new();
                for value in current_layer {
                    let neighbors = connections.get(&value).expect("unknown light");
                    for &neighbor in neighbors {
                        // visited = {4}
                        if visited.insert(neighbor) {
                            distances.insert(neighbor, distance + 1);
                            next_layer.insert(neighbor);
                        }
                    }
                }
                current_layer = next_layer;
                distance += 1;
            }
            // println!("For corner {id} Distance map is {distances:?}");
            results.push(distances);
        }
    }
    assert_eq!(results.len(), 4, "expected four corners");

    // find the light ID that is equal distance from all four corners in each map in results.
    // a lotta borrowing going on here. Type hints should help to do this independently
    let corner_a = &results[0];
    let max_distance = *corner_a.values().max().unwrap();
    let distance_l = max_distance / 2;
    let (&corner_a_id, _) = corner_a
        .iter()
        .find(|&(_, &distance)| distance == 0)
        .expect("missing starting corner");

    let corner_b = results
        .iter()
        .find(|map| map.get(&corner_a_id) == Some(&distance_l))
        .expect("missing adjacent corner");

    println!("L is {distance_l}");
    // assert_eq!(connections.len(), (distance_l + 1) * (distance_l + 1));
    let mut coordinates: HashMap<u64, (i64, i64)> = HashMap::new();
    for target_id in [1, 2, 3, 2026] {
        let distance_from_a = *corner_a.get(&target_id).expect("missing target");
        let distance_from_b = *corner_b.get(&target_id).expect("missing target");
        let y = (distance_from_a + distance_from_b - distance_l) / 2;
        let x = distance_from_a - y;
        let x = x as i64;
        let y = y as i64;
        coordinates.insert(target_id, (x, y));
        println!("Temp coordinates of light id {target_id} are ({x},{y})");
    }
    // target coordinates light 1 (47, 30)
    // transform coodrinates until we find all three lights in the first map's transforms.
    // target coordinates light 2 (29, 59)
    // target coordinates light 3 (56, 35)
    // first loop, two iterations, one keep one swap
    let target_coords: Vec<(i64, i64)> = vec![(47, 30), (29, 59), (56, 35)];
    for swap_axes in [false, true] {
        for x_sign in [1_i64, -1] {
            for y_sign in [1_i64, -1] {
                let &(x, y) = coordinates.get(&1).expect("missing light 1");
                let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                let transformed = (x * x_sign, y * y_sign);

                // calculate needed shift here
                let shift_x = target_coords[0].0 - transformed.0;
                let shift_y = target_coords[0].1 - transformed.1;

                let mut matches_all = true;

                for (i, target) in target_coords.iter().enumerate() {
                    let light_id = (i + 1) as u64;
                    let &(x, y) = coordinates.get(&light_id).expect("missing light");
                    // try a swap of new coordinates
                    let (x, y) = if swap_axes { (y, x) } else { (x, y) };

                    // try both negation positions
                    let positioned = (x * x_sign + shift_x, y * y_sign + shift_y);

                    if positioned != *target {
                        matches_all = false;
                        break;
                    }
                }

                if matches_all {
                    println!(
                        "Matched: swap={swap_axes}, signs=({x_sign},{y_sign}), shift=({shift_x},{shift_y})"
                    );
                    let &(x, y) = coordinates.get(&2026).expect("missing light 2026");
                    let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                    let positioned = (x * x_sign + shift_x, y * y_sign + shift_y);
                    println!("Light 2026: {},{}", positioned.0, positioned.1);
                }
            }
        }
    }

    for (&light_id, &expected_distance) in &results[0] {
        let mut matches_all = true;

        for corner_map in &results[1..] {
            if corner_map.get(&light_id) != Some(&expected_distance) {
                matches_all = false;
                break;
            }
        }

        if matches_all {
            println!("Center light: {light_id}");
        }
    }
}
