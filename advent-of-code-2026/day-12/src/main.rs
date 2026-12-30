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

fn summarize_exits(
    layouts: &HashMap<u8, Vec<Vec<u8>>>,
    tables: &HashMap<u8, [[Option<usize>; 4]; 4]>,
) -> HashMap<u8, [[Option<usize>; 4]; 4]> {
    let mut summaries: HashMap<u8, [[Option<usize>; 4]; 4]> = HashMap::new();
    for (&name, room_layout) in layouts {
        let region_graph = build_graph(room_layout, tables);
        let width = room_layout[0].len();
        let height = room_layout.len();
        let mut boundary: Vec<usize> = Vec::new();

        for row in 0..height {
            boundary.push((row * width) * 4); // left
            boundary.push((row * width + width - 1) * 4 + 1); // right
        }

        for col in 0..width {
            boundary.push(col * 4 + 2); // top
            boundary.push(((height - 1) * width + col) * 4 + 3); // bottom
        }

        assert_eq!(boundary.len(), 2 * height + 2 * width);
        let mut dead_ends: Vec<usize> = Vec::new();
        for &start in &boundary {
            let mut reaches_another = false;
            for &goal in &boundary {
                if start == goal {
                    continue;
                }
                if shortest_distance(&region_graph, start, goal).is_some() {
                    reaches_another = true;
                    break;
                }
            }
            // record start as dead end
            if !reaches_another {
                dead_ends.push(start);
            }
        }

        // ensure non-middle openings are dead ends
        // let middle_openings = [40, 57, 10, 91];
        let middle_row = height / 2;
        let middle_col = width / 2;

        let middle_openings = [
            (middle_row * width) * 4,
            (middle_row * width + width - 1) * 4 + 1,
            middle_col * 4 + 2,
            ((height - 1) * width + middle_col) * 4 + 3,
        ];
        for &node in &boundary {
            if !middle_openings.contains(&node) {
                assert!(dead_ends.contains(&node));
            }
        }
        let mut summary = [[None; 4]; 4];

        for (from, &start) in middle_openings.iter().enumerate() {
            for (to, &goal) in middle_openings.iter().enumerate() {
                summary[from][to] = shortest_distance(&region_graph, start, goal);
            }
        }

        summaries.insert(name, summary);
    }
    summaries
}

fn main() {
    let input = include_str!("input.txt");
    let mut layouts: HashMap<u8, Vec<Vec<u8>>> = HashMap::new();
    let mut boards: HashMap<u8, Vec<Vec<u8>>> = HashMap::new();

    for room in input.split("Room \"").skip(1) {
        let (name, diagrams) = room
            .split_once("\":")
            .expect("room header must end with quote and colon");

        assert_eq!(name.len(), 1, "room name must be one ASCII character");
        let name = name.as_bytes()[0];

        let (recursive, mundane) = diagrams
            .trim()
            .split_once("\n\n")
            .expect("room must contain two diagrams");

        let recursive_grid = recursive
            .lines()
            .map(|line| line.as_bytes().to_vec())
            .collect();

        let mundane_grid = mundane
            .lines()
            .map(|line| line.as_bytes().to_vec())
            .collect();

        layouts.insert(name, recursive_grid);
        boards.insert(name, mundane_grid);
    }
    assert_eq!(layouts.len(), 36);
    assert_eq!(boards.len(), 36);
    assert_eq!(boards[&b'T'].len(), 19);
    // Example layouts and boards
    /*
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
    */
    // single template layout
    let layout = layouts[&b'T'].clone();
    /*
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
    */
    let mut tables: HashMap<u8, [[Option<usize>; 4]; 4]> = HashMap::new();
    let size = boards[&b'T'].len() as isize;
    let middle = size / 2;
    let last = size - 1;

    let doorways = [(middle, 0), (middle, last), (0, middle), (last, middle)];
    // let doorways = [(2, 0), (2, 4), (0, 2), (4, 2)];
    // populate tables
    for (&name, board) in &boards {
        tables.insert(name, doorway_distances(board, &doorways));
    }

    let graph = build_graph(&layout, &tables);

    let summaries = summarize_exits(&layouts, &tables);

    // assert_eq!(summaries[&b't'][0][3], Some(24)); // left to bottom
    assert_eq!(summaries[&b't'][0][1], None); // left to right
    assert_eq!(summaries.len(), layouts.len());
    // assert_eq!(summaries.len(), 4);
    // assert_eq!(summaries[&b'T'][0][1], Some(40));
    // assert_eq!(summaries[&b'2'][0][2], Some(24));
    // assert_eq!(summaries[&b'9'][0][1], None);

    let round_two = summarize_exits(&layouts, &summaries);
    // assert_eq!(round_two[&b'T'][0][1], Some(222));

    let mut current = round_two;

    for round in 3..=9 {
        let next = summarize_exits(&layouts, &current);
        current = next;
        println!("Round {round}: {:?}", current[&b'T'][0][1]);
    }
    /*
    // expand our layout to a big one
    let expanded_layout = expand_layout(&layout, &layouts);
    let expanded_width = expanded_layout[0].len();
    let expanded_height = expanded_layout.len();
    let expanded_maze = expand_layout(&expanded_layout, &boards);
    // expand the graph from all layouts
    let expand_graph = build_graph(&expanded_layout, &tables);
    // get all right edge entrances (doorways)
    // loop over all exits to run distances_from_exit on a single doorway
    // to each left exit. Store the shortest path for that iteration
    // repeat until done. Outside loop return shortest path doorway coordinates.
    let mut entrances: Vec<(isize, isize)> = Vec::new();
    let mut exits: Vec<(isize, isize)> = Vec::new();
    let last_col = expanded_maze[0].len() - 1;
    for (row, tiles) in expanded_maze.iter().enumerate() {
        // left entrances
        if tiles[0] == b'.' {
            entrances.push((row as isize, 0));
        }
        // right exits
        if tiles[last_col] == b'.' {
            exits.push((row as isize, last_col as isize));
        }
    }
    let mut best: Option<(usize, (isize, isize), (isize, isize))> = None;
    // let big_board = expand_layout(&layout, &boards);
    for &exit in &exits {
        let distances = distances_from_exit(&expanded_maze, exit);
        for &entrance in &entrances {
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
    let (bfs_steps, _, _) = best.expect("expanded maze must have a route");
    assert_eq!(graph_best, Some(bfs_steps));
    println!("One-expansion graph minimum: {graph_best:?}");
    */
}
