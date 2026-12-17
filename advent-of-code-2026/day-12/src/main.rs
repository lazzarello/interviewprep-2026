use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::{HashMap, HashSet};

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

// eight board expansions produce ~ 95 trillion cells, BFS won't work at scale
fn distances_from_exit(board: &[Vec<u8>], exit: (isize, isize)) -> HashMap<(isize, isize), usize> {
    let steps = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let mut distances: HashMap<(isize, isize), usize> = HashMap::from([(exit, 0)]);
    let mut visited = HashSet::from([exit]);
    let mut current_layer = HashSet::from([exit]);
    let mut layer_counter = 0;
    while !current_layer.is_empty() {
        let mut next_layer = HashSet::new();
        for (row, col) in current_layer {
            for (dr, dc) in steps {
                let neighbor = (row + dr, col + dc);
                match tile_at(board, neighbor.0, neighbor.1) {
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

fn doorway_distances(board: &[Vec<u8>], doorways: &[(isize, isize); 4]) -> [[Option<usize>; 4]; 4] {
    let mut table: [[Option<usize>; 4]; 4] = [[None; 4]; 4];
    for (from, &doorway) in doorways.iter().enumerate() {
        let distance = distances_from_exit(board, doorway);
        for (to, destination) in doorways.iter().enumerate() {
            table[from][to] = distance.get(destination).copied();
            // println!(
            //    "{doorway:?} -> {destination:?}: {:?}",
            //    distance.get(destination)
            //);
        }
    }
    table
}

// LFG Dijkstra's Algorithm!
fn shortest_distance(graph: &[Vec<(usize, usize)>], start: usize, goal: usize) -> Option<usize> {
    let mut best = vec![usize::MAX; graph.len()];
    let mut pending = BinaryHeap::new();
    best[start] = 0;
    pending.push(Reverse((0usize, start)));
    while let Some(Reverse((cost, node))) = pending.pop() {
        // search logic here
        if cost != best[node] {
            continue;
        }
        if goal == node {
            return Some(cost);
        }
        for &(neighbor, weight) in &graph[node] {
            let candidate = cost + weight;
            if candidate < best[neighbor] {
                // update best distance
                best[neighbor] = candidate;
                pending.push(Reverse((candidate, neighbor)));
            }
        }
    }
    None
}

fn build_graph(
    layout: &[Vec<u8>],
    tables: &HashMap<u8, [[Option<usize>; 4]; 4]>,
) -> Vec<Vec<(usize, usize)>> {
    let width = layout[0].len();
    let height = layout.len();
    let mut graph: Vec<Vec<(usize, usize)>> = vec![Vec::new(); height * width * 4];

    // select a room and its table
    for row in 0..height {
        for col in 0..width {
            let room_id = row * width + col;
            let base = room_id * 4;
            let name = layout[row][col];
            let table = &tables[&name];
            // build graph
            for from in 0..4 {
                for to in 0..4 {
                    if from == to {
                        continue;
                    }

                    if let Some(weight) = table[from][to] {
                        graph[base + from].push((base + to, weight));
                    }
                }
            }
            // build horizontal connections and
            // prevent wrapping to the next row
            if col + 1 < width {
                // this room's right doorway
                let right_door = base + 1;
                // the next room in the same row
                let neighbor_left = (room_id + 1) * 4;
                // edges cost 1 floor-tile step
                graph[right_door].push((neighbor_left, 1));
                graph[neighbor_left].push((right_door, 1));
            }
            // build vertical connections
            if row + 1 < height {
                let bottom_door = base + 3;
                let neigbor_top = (room_id + width) * 4 + 2;

                graph[bottom_door].push((neigbor_top, 1));
                graph[neigbor_top].push((bottom_door, 1));
            }
        }
    }
    graph
}

fn expand_layout(layout: &[Vec<u8>], layouts: &HashMap<u8, Vec<Vec<u8>>>) -> Vec<Vec<u8>> {
    let room_size = layouts[&b'T'].len();
    let mut big_board: Vec<Vec<u8>> = Vec::new();
    // this is cool, it scans by rows from top left to bottom right
    // and extends each vector with extend_from_slice and pushes each
    // new row into big board until it's reached the end
    for room_row in layout {
        for local_row in 0..room_size {
            let mut row = Vec::new();
            for room_name in room_row {
                row.extend_from_slice(&layouts[room_name][local_row]);
            }
            big_board.push(row);
        }
    }
    big_board
}

fn main() {
    let layouts: HashMap<u8, Vec<Vec<u8>>> = HashMap::from([
        (
            b'T',
            vec![
                b"92tt9".to_vec(),
                b"2929t".to_vec(),
                b"TTt2T".to_vec(),
                b"ttt29".to_vec(),
                b"99t9t".to_vec(),
            ],
        ),
        (
            b't',
            vec![
                b"t9tt9".to_vec(),
                b"9t2tt".to_vec(),
                b"t9t9t".to_vec(),
                b"tt22t".to_vec(),
                b"9tt29".to_vec(),
            ],
        ),
        (
            b'9',
            vec![
                b"92229".to_vec(),
                b"ttt9t".to_vec(),
                b"t2ttt".to_vec(),
                b"t9t29".to_vec(),
                b"9tt9t".to_vec(),
            ],
        ),
        (
            b'2',
            vec![
                b"92299".to_vec(),
                b"222t2".to_vec(),
                b"222t2".to_vec(),
                b"9t222".to_vec(),
                b"29229".to_vec(),
            ],
        ),
    ]);

    let layout = layouts[&b'T'].clone();

    let boards: HashMap<u8, Vec<Vec<u8>>> = HashMap::from([
        (
            b'T',
            vec![
                b"##.##".to_vec(),
                b"##..#".to_vec(),
                b"..#..".to_vec(),
                b"#...#".to_vec(),
                b"##.##".to_vec(),
            ],
        ),
        (
            b't',
            vec![
                b"##.##".to_vec(),
                b"##..#".to_vec(),
                b"..#..".to_vec(),
                b"#..##".to_vec(),
                b"##.##".to_vec(),
            ],
        ),
        (
            b'9',
            vec![
                b"##.##".to_vec(),
                b"###.#".to_vec(),
                b"..#..".to_vec(),
                b"#.###".to_vec(),
                b"##.##".to_vec(),
            ],
        ),
        (
            b'2',
            vec![
                b"##.##".to_vec(),
                b"#..##".to_vec(),
                b"..#..".to_vec(),
                b"##..#".to_vec(),
                b"##.##".to_vec(),
            ],
        ),
    ]);

    let width = layout[0].len();
    let height = layout.len();
    // build a 100 node graph
    let mut tables: HashMap<u8, [[Option<usize>; 4]; 4]> = HashMap::new();
    let doorways = [(2, 0), (2, 4), (0, 2), (4, 2)];

    // populate tables
    for (&name, board) in &boards {
        tables.insert(name, doorway_distances(board, &doorways));
    }

    let graph = build_graph(&layout, &tables);

    let expanded_layout = expand_layout(&layout, &layouts);
    let expanded_width = expanded_layout[0].len();
    let expanded_height = expanded_layout.len();

    assert_eq!(expanded_layout.len(), 25);
    assert!(expanded_layout.iter().all(|row| row.len() == 25));
    assert_eq!(expanded_layout[0].as_slice(), b"9222992299t9tt9t9tt992229");

    // expand the graph from all layouts
    let expand_graph = build_graph(&expanded_layout, &tables);
    assert_eq!(expand_graph.len(), 2500);
    // get all right edge entrances (doorways)
    // loop over all exits to run distances_from_exit on a single doorway
    // to each left exit. Store the shortest path for that iteration
    // repeat until done. Outside loop return shortest path doorway coordinates.
    let entrances = [(2, 0), (7, 0), (12, 0), (17, 0), (22, 0)];
    let exits = [(2, 24), (7, 24), (12, 24), (17, 24), (22, 24)];
    let mut best: Option<(usize, (isize, isize), (isize, isize))> = None;
    let big_board = expand_layout(&layout, &boards);
    for exit in exits {
        let distances = distances_from_exit(&big_board, exit);
        for entrance in entrances {
            // if some steps can be found in distances for the entrance,
            // let improves match best and assign None if true,
            // or assign a new value if steps is less than a type of (usize, (isize, isize),
            // (isize,isize) but we ignore the last two only referencing best_steps.
            // if improves exists (the Some case not the None case) set best to (steps, entrance, exit)
            if let Some(&steps) = distances.get(&entrance) {
                let improves = match best {
                    None => true,
                    Some((best_steps, _, _)) => steps < best_steps,
                };

                if improves {
                    best = Some((steps, entrance, exit));
                }
            }
        }
    }
    println!("Best route: {best:?}");
    // run Dijkstra on the completed graph
    // hard-code best route. TODO calculate best route from results
    assert_eq!(shortest_distance(&graph, 40, 57), Some(40));
    // check every entrance-exit combination
    let mut graph_best: Option<usize> = None;
    for entrance_row in 0..expanded_height {
        for exit_row in 0..expanded_height {
            // for entrance_row in 0..height {
            //    for exit_row in 0..height {
            let start = (entrance_row * expanded_width) * 4;
            let goal = (exit_row * expanded_width + expanded_width - 1) * 4 + 1;
            if let Some(steps) = shortest_distance(&expand_graph, start, goal) {
                let improves = match graph_best {
                    None => true,
                    Some(best_steps) => steps < best_steps,
                };

                if improves {
                    graph_best = Some(steps);
                }
            }
        }
    }
    // assert_eq!(graph_best, Some(40));
    println!("One-expansion graph minimum: {graph_best:?}");
}
