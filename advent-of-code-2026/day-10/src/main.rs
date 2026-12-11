use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

fn tile_at(board: &[Vec<u8>], row: isize, col: isize) -> Option<u8> {
    if row < 0 || col < 0 {
        return None;
    }

    let row = row as usize;
    let col = col as usize;
    if row >= board.len() || col >= board[row].len() {
        return None;
    }

    Some(board[row][col])
}

fn broadcast(
    board: &[Vec<u8>],
    positions: &[(isize, isize)],
    step: (isize, isize),
) -> Vec<(isize, isize)> {
    let mut new_positions = Vec::new();
    let (dr, dc) = step;
    for &(row, col) in positions {
        // calculate the candidate destination
        let candidate = (row + dr, col + dc);
        match tile_at(board, candidate.0, candidate.1) {
            Some(b'#') | None => new_positions.push((row, col)),
            _ => new_positions.push(candidate),
        }
    }
    new_positions
}

fn distances_from_shelter(
    board: &[Vec<u8>],
    shelter: (isize, isize),
) -> HashMap<(isize, isize), usize> {
    let steps = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let mut distances: HashMap<(isize, isize), usize> = HashMap::from([(shelter, 0)]);
    let mut visited = HashSet::from([shelter]);
    let mut current_layer = HashSet::from([shelter]);
    let mut layer_counter = 0;
    while !current_layer.is_empty() {
        let mut next_layer = HashSet::new();
        for (row, col) in current_layer {
            for (dr, dc) in steps {
                let neighbor = (row + dr, col + dc);
                match tile_at(&board, neighbor.0, neighbor.1) {
                    Some(b'#') | None => continue,
                    _ => {
                        if visited.insert(neighbor) {
                            distances.insert(neighbor, layer_counter + 1);
                            next_layer.insert(neighbor);
                        }
                    }
                }
            }
        }
        current_layer = next_layer;
        layer_counter += 1;
    }
    distances
}

fn remaining_lower_bound(
    positions: &[(isize, isize)],
    distance_maps: &[HashMap<(isize, isize), usize>],
) -> usize {
    // return the largest individual remaining distance
    let mut largest = 0;
    for (i, position) in positions.iter().enumerate() {
        let remaining = *distance_maps[i]
            .get(&position)
            .expect("robot position must reach its shelter");
        largest = largest.max(remaining);
    }
    largest
}

fn main() {
    // navigate robots to shelter
    // paths (.), crystals (#), robots (@), and shelters (S)
    // there are many regions
    let input = include_str!("input.txt");
    let mut regions: Vec<Vec<Vec<u8>>> = Vec::new();

    for block in input.trim().split("\n\n") {
        let mut board: Vec<Vec<u8>> = Vec::new();

        for line in block.lines() {
            board.push(line.as_bytes().to_vec());
        }
        regions.push(board);
    }

    /*
    let regions: Vec<Vec<Vec<u8>>> = vec![
        vec![
            b"###################".to_vec(),
            b"#@#...#@....#@....#".to_vec(),
            b"#.#.#.#.###.#.#####".to_vec(),
            b"#...#.#.#.#.#.#...#".to_vec(),
            b"#.#####.#.#.#.#.#.#".to_vec(),
            b"#....S#...#S#...#S#".to_vec(),
            b"###################".to_vec(),
        ],
        vec![
            b"#########################".to_vec(),
            b"#@..#.#@....#@..#.#@....#".to_vec(),
            b"#.###.#.#####.#.#.#####.#".to_vec(),
            b"#.....#.#...#.#.#.#.#...#".to_vec(),
            b"#####.#.#.###.###.#.#.###".to_vec(),
            b"#....S#....S#....S#....S#".to_vec(),
            b"#########################".to_vec(),
        ],
        vec![
            b"#########################".to_vec(),
            b"#@..#...#@....#.#@......#".to_vec(),
            b"#.#.#.#.#.#####.#.#.#####".to_vec(),
            b"#.#...#.#.#.....#.#.....#".to_vec(),
            b"#.#######.#.###.#.#####.#".to_vec(),
            b"#...#...#.#...#.#.#...#.#".to_vec(),
            b"#.#.#.###.###.#.#.###.#.#".to_vec(),
            b"#.#....S#.....#S#...#..S#".to_vec(),
            b"#########################".to_vec(),
        ],
    ];
    */

    // key concept, coordinates on the grid are really important!
    // That's how we locate unique things
    let steps = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let mut product = 1;

    for region in &regions {
        // scan the grid and collect robot/shelter coordinates
        let mut sum = 0;
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let mut crystals = 0;
        for row in 0..region.len() {
            for col in 0..region[row].len() {
                match region[row][col] {
                    // I think we need to give robots some kind of ID
                    b'@' => robots.push((row as isize, col as isize)),
                    // perhaps also give shelters an ID too?
                    b'S' => shelters.push((row as isize, col as isize)),
                    // not sure if we even need to know crystals, only paths
                    b'#' => crystals += 1,
                    _ => {}
                };
            }
        }
        let mut distance_maps: Vec<HashMap<(isize, isize), usize>> = Vec::new();
        for &shelter in &shelters {
            distance_maps.push(distances_from_shelter(region, shelter));
        }
        let mut pending = BinaryHeap::new();
        let initial_h = remaining_lower_bound(&robots, &distance_maps);

        pending.push(Reverse((initial_h, 0usize, robots.clone())));
        let mut best_g = HashMap::from([(robots.clone(), 0usize)]);

        // select our first robot coordinates
        // let start = robots[0];
        // loop through all robot coordinates and do BFS stuff
        // part 2 doesn't loop through each robot position, it uses all robot positions to move...how?
        // let mut visited: HashSet<Vec<(isize, isize)>> = HashSet::from([robots.clone()]);
        // let mut current_layer: HashSet<Vec<(isize, isize)>> = HashSet::from([robots.clone()]);
        // let mut layer_counter = 0;
        // for (i, &start) in robots.iter().enumerate() {
        // let mut distances: HashMap<(isize, isize), usize> = HashMap::from([(start, 0)]);
        // let mut visited = HashSet::from([start]);
        // let mut current_layer = HashSet::from([start]);
        // let mut layer_counter = 0;
        //
        // Group BFS search (not memory efficient for real data)
        // 'search: while !current_layer.is_empty() {
        // Try A* search where f = g + h
        while let Some(Reverse((f, g, positions))) = pending.pop() {
            if best_g.get(&positions) != Some(&g) {
                continue;
            }
            // println!("Exploring: f={f}, broadcasts={g}, positions={positions:?}");
            let all_sheltered = positions
                .iter()
                .all(|&(row, col)| tile_at(region, row, col) == Some(b'S'));

            if all_sheltered {
                product *= g;
                println!("Minimum broadcasts: {g}");
                break;
            }

            for step in steps {
                let next_positions = broadcast(region, &positions, step);
                let next_g = g + 1;
                let next_h = remaining_lower_bound(&next_positions, &distance_maps);
                let next_f = next_g + next_h;
                // decide wether this route is worth adding to pending
                let improves = match best_g.get(&next_positions) {
                    Some(&old_g) => next_g < old_g,
                    None => true,
                };

                if improves {
                    best_g.insert(next_positions.clone(), next_g);
                    pending.push(Reverse((next_f, next_g, next_positions)));
                }
            }
        }
        // println!(
        //     "Distance from robot {i} to first shelter: {:?}",
        //     distances.get(&shelters[i])
        // );
        // sum += distances.get(&shelters[i]).unwrap();
        // }
        // product *= sum;
        // println!("instruction for this region is {sum}");
    }
    println!("product of instructions is {product}");

    // let positions = [(1, 1), (1, 7), (1, 13)];
    // assert_eq!(
    //    broadcast(&regions[0], &positions, steps[1]),
    //    vec!((1, 1), (1, 8), (1, 14))
    // );
}

#[test]
fn shelter_distances_are_correct() {
    let board = vec![b"######".to_vec(), b"#@..S#".to_vec(), b"######".to_vec()];
    let distances = distances_from_shelter(&board, (1, 4));
    let distance_maps = vec![distances.clone()];

    assert_eq!(distances.get(&(1, 4)), Some(&0));
    assert_eq!(distances.get(&(1, 1)), Some(&3));
    assert_eq!(distances.get(&(0, 0)), None);
    assert_eq!(remaining_lower_bound(&[(1, 1)], &distance_maps), 3);
}
