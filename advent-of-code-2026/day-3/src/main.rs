use std::fs;

fn main() {
    // Read the board as a ? vector? array of arrays?
    // Apply this formula for each tree match
    // x = column, y = row, s = steps for a side to make a square
    // Choosing s needs to know the size of the board.
    // The top left x must have a max value < board_size
    // A square looks like this
    // (x, y) (x + s, y) (x, y + s) (x + s, y + s)
    /*
    let board: Vec<Vec<u8>> = vec![
        vec![b'.', b'.', b'.', b'.', b'.'],
        vec![b'.', b'.', b'.', b'#', b'.'],
        vec![b'.', b'.', b'.', b'.', b'.'],
    ];

    // neat syntax!
    let board: Vec<Vec<u8>> = vec![
        b"#####".to_vec(),
        b"#####".to_vec(),
        b"#####".to_vec(),
        b"#####".to_vec(),
        b"#####".to_vec(),
    ];
    */
    let mut count = 0;
    let input = fs::read_to_string("src/input.txt").expect("could not read input.txt");
    let mut board: Vec<Vec<u8>> = Vec::new();
    for line in input.lines() {
        let row = line.as_bytes().to_vec();
        board.push(row);
    }

    let board_size = (board[0].len(), board.len());
    // alternatively, use `for (y, row) in board.iter().enumerate()`
    for y in 0..board_size.1 {
        for x in 0..board_size.0 {
            // algorithm to find squares here
            if board[y][x] == b'#' {
                let right_room = board_size.0 - 1 - x;
                let down_room = board_size.1 - 1 - y;
                for dx in 1..=right_room.min(down_room) {
                    for dy in 0..=x.min(down_room - dx) {
                        // now side is not a single distance
                        // it is a distance so dx = steps right and dy = steps down
                        // 90° clockwise is (-dy, dx) so (3,1) becomes (-1, 3) which means we can move
                        // left and right.
                        // A = (x, y)
                        // B = (x + dx, y + dy)
                        // C = (x  dx - dy, y + dy + dx)
                        // D = (x - dy, y + dx)
                        if board[y + dy][x + dx] == b'#'
                            && board[y + dy + dx][x + dx - dy] == b'#'
                            && board[y + dx][x - dy] == b'#'
                        {
                            count += 1;
                            // println!("Found {} SQUARE", count);
                        }
                    }
                    // println!("Found tree at ({}, {})", x, y);
                }
            }
        }
    }
    println!("Found {count} squares.");
    // assert_eq!(count, 30);
}
