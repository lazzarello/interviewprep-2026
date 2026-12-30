# Day 3 evaluation

## Implementation and approach

The pair built a Rust square counter in `src/main.rs`, starting with grid-aligned squares and extending it to all rotations. Only the four corner cells must contain trees; other cells do not matter.

The approach was concrete example → coordinate formulas → bounded loops → small examples → real input. Lee wrote the initial traversal and corner checks, using IDE feedback to resolve type errors. For Part 2, after prolonged difficulty with the geometry and loop bounds, the agent supplied the final nested-loop replacement. The current program reads `src/input.txt` into a string, converts each line into a byte-vector row, and prints the total. It uses no external dependencies.

## Core concept and invariant

A side is an integer movement, not an absolute position. With columns increasing rightward and rows downward, rotating movement `(dx, dy)` clockwise by 90° gives `(-dy, dx)`. Starting at A, the corners are:

```text
A = (x,           y)
B = (x + dx,      y + dy)
C = (x + dx - dy, y + dy + dx)
D = (x - dy,      y + dx)
```

These movements guarantee equal, perpendicular sides without trigonometry. A is already a tree; the counter increments only when B, C, and D are also trees.

The loops require `dx >= 1` and `dy >= 0`, with bounds keeping every corner inside the board. Every square is visited once: A is its unique topmost corner when tilted, or its top-left corner when aligned. `dy = 0` retains Part 1 squares.

## Learning observed

- **Grid distances and bounds:** Lee initially confused rectangles with squares, intervening cells with step counts, and coordinates with distances. Through examples and an out-of-bounds trace, Lee reached the rule that the smaller of rightward and downward room limits the square. An initial odd-length-only proposal was corrected; even lengths were subsequently tested successfully.
- **Rust representation and loading:** Arrays and vectors were initially treated as synonyms. The session clarified fixed array sizes, nested `vec!` construction, `board[y][x]`, ASCII bytes, and converting file text into rows. Lee subsequently reported running the real input successfully.
- **Ownership and diagnostics:** Automatic borrowing in `.len()` needed direct explanation. Compiler warnings about an unread counter were distinguished from Clippy's iterator suggestions. The history does not demonstrate independent mastery of these distinctions.
- **Rotated geometry:** Lee correctly calculated concrete coordinate differences and several corner positions, but repeatedly mixed position coordinates with movement components and signs. Switching between starting from A and C in the agent's explanations contributed to confusion. The final implementation worked with explicit assistance; independent derivation or reconstruction was not demonstrated. Lee identified graph paper as a useful next aid.

## Evidenced verification

Lee confirmed Part 1 examples producing 1, 5, and 30 squares, then reported 270 for the real input. The session records a separate temporary Rust harness passing all eight Part 2 README examples and additional small boundary cases. Lee reported 821 for the real input and confirmed it was correct. The current crate contains no automated tests; the old assertion is commented out. No new execution was performed for this documentation.
