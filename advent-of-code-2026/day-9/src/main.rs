/*
# is an obstruction; no traces can pass through this tile.
. is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
| is a vertical trace. It connects to the tiles above and below it.
- is a horizontal trace. It connects to its left and right.
The last four types of tiles are all corner-shaped traces:
    F connects to the tile below it and the tile to the right.
    7 connects to the tile below it and the tile to the left.
    L connects to the tile above it and the tile to the right.
    J connects to the tile above it and the tile to the left.
*/
fn connections(shape: u8) -> Option<[bool; 4]> {
    match shape {
        // Order left, right, up, down
        b'-' => Some([true, true, false, false]),
        b'|' => Some([false, false, true, true]),
        b'F' => Some([false, true, false, true]),
        b'7' => Some([true, false, false, true]),
        b'L' => Some([false, true, true, false]),
        b'J' => Some([true, false, true, false]),
        _ => None,
    }
}

fn get_neighbor_match(neighbor: Option<u8>, opening: bool, index: usize) -> bool {
    match neighbor {
        None | Some(b'#') => !opening,
        Some(b'.') => true,
        Some(tile) => connections(tile).expect("known trace shape")[index] == opening,
    }
}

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
fn rules(candidate: u8, board: &[Vec<u8>], row: usize, col: usize) -> bool {
    let openings = connections(candidate).expect("known candidate shape");
    let r = row as isize;
    let c = col as isize;
    let neighbors = [
        tile_at(board, r, c - 1),
        tile_at(board, r, c + 1),
        tile_at(board, r - 1, c),
        tile_at(board, r + 1, c),
    ];

    let opposite = [1, 0, 3, 2];
    for i in 0..=3 {
        let result = get_neighbor_match(neighbors[i], openings[i], opposite[i]);
        if !result {
            return false;
        }
    }
    true
}

fn closed_loop_len(board: &[Vec<u8>], start: (isize, isize)) -> Option<usize> {
    let steps = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let opposite = [1, 0, 3, 2];
    let mut current = start;
    let mut entered_from: Option<usize> = None;
    let mut count = 0;

    loop {
        let tile = tile_at(board, current.0, current.1)?;
        let openings = connections(tile)?;

        // this tile doesn't connect back the way we entered, return none
        if let Some(side) = entered_from
            && !openings[side]
        {
            return None;
        }

        // we found a loop, return the number of distinct tiles visited.
        if count > 0 && current == start {
            return Some(count);
        }
        count += 1;

        // scan all four direction and take the first open side that isn't the way back in
        for direction in 0..4 {
            // if this direction is allowed and
            // it is not where we entered
            if openings[direction] && entered_from != Some(direction) {
                // get row/col offsets for this direction
                let (dr, dc) = steps[direction];
                // take the current step
                current = (current.0 + dr, current.1 + dc);
                // set entered_from to the opposite direction
                entered_from = Some(opposite[direction]);
                break;
            }
        }
    }
}

fn closes_too_soon(board: &[Vec<u8>], row: usize, col: usize, valid_tiles: usize) -> bool {
    match closed_loop_len(board, (row as isize, col as isize)) {
        Some(n) => n < valid_tiles,
        None => false,
    }
}

fn run_repair_loop(board: &mut [Vec<u8>], valid_tiles: usize) -> bool {
    let shapes = b"|-F7LJ";
    loop {
        let mut changed = false;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                if board[row][col] != b'.' {
                    continue;
                }

                let mut candidates = Vec::new();

                for &shape in shapes {
                    if rules(shape, board, row, col) {
                        candidates.push(shape);
                    }
                }
                if candidates.len() == 0 {
                    return false;
                } else if candidates.len() == 1 {
                    // this is a forced placement
                    board[row][col] = candidates[0];
                    changed = true;
                    if closes_too_soon(board, row, col, valid_tiles) {
                        return false;
                    };
                }
            }
        }
        if !changed {
            return true;
        }
    }
}

fn solve(mut board: Vec<Vec<u8>>, valid_tiles: usize, calls: &mut u64) -> Option<Vec<Vec<u8>>> {
    *calls += 1;
    if *calls == 1 || *calls % 1000 == 0 {
        eprintln!("Visited {} board states", *calls);
    }
    let shapes = b"|-F7LJ";
    // forward repair for whole board
    if !run_repair_loop(&mut board, valid_tiles) {
        return None;
    };

    match closed_loop_len(&board, (0, 0)) {
        Some(n) if n == valid_tiles => return Some(board),
        Some(_) => return None,
        None => {}
    }
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            if board[row][col] != b'.' {
                continue;
            }
            for &shape in shapes {
                if !rules(shape, &board, row, col) {
                    continue;
                }
                let mut trial = board.clone();
                // try all the shapes
                // a guessed placement
                trial[row][col] = shape;
                if closes_too_soon(&trial, row, col, valid_tiles) {
                    continue;
                }
                if let Some(solved) = solve(trial, valid_tiles, calls) {
                    return Some(solved);
                }
            }
            return None;
        }
    }
    None
}

fn main() {
    /*
    let mut board: Vec<Vec<u8>> = vec![
        b"...#..".to_vec(),
        b"......".to_vec(),
        b"F...F.".to_vec(),
        b"L..7..".to_vec(),
        b"......".to_vec(),
        b"...#..".to_vec(),
    ];
    */
    // impossible board
    // let mut board: Vec<Vec<u8>> = vec![b"F7..".to_vec(), b"LJ..".to_vec()];
    let mut board = Vec::new();
    for line in include_str!("input.txt").lines() {
        board.push(line.as_bytes().to_vec());
    }
    let mut valid_tiles = 0;
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            // reject any loop that closes before it includes every non-wall tile
            if board[row][col] != b'#' {
                valid_tiles += 1;
            }
        }
    }

    let mut calls: u64 = 0;
    match solve(board, valid_tiles, &mut calls) {
        Some(board) => {
            // puzzle board is too big to print
            for row in &board {
                let line = std::str::from_utf8(row).expect("board contains only ASCII");
                println!("{line}");
            }
            let mut time = 0u64;
            // traverse the whole board from top-left
            for row in 0..board.len() {
                for col in 0..board[row].len() {
                    let base = match board[row][col] {
                        b'|' => 2,
                        b'-' => 3,
                        b'F' => 5,
                        b'7' => 7,
                        b'L' => 11,
                        b'J' => 13,
                        _ => 0,
                    };
                    let position_factor = 1 + row as u64 + 1000 * col as u64;
                    time += base * position_factor;
                }
            }
            println!("{time} microseconds");
        }
        None => {
            println!("need more work");
        }
    }
}
