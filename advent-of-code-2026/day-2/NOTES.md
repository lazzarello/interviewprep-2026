# Day 2 Lab Notes: Sorting vs. Counting

## The rule

The robot starts at red on the repeating wheel `roygbv`. Every instruction moves it forward to the next occurrence of its target color. Matching the current color means a full lap of six moves, not zero.

For current and target indices:

- Target ahead: `target - current`.
- Target at or behind the current position: `colors.len() - current + target`.

Part two allows rearranging the instructions, but each existing instruction must be used exactly once. At each step, choose the remaining instruction that produces the longest move.

## Sorting approach

Starting at red, the preference order is:

```text
r, v, b, g, y, o
```

Use every occurrence of the current color first: each gives the maximum distance of six. Once that color is exhausted, work backward around the wheel, skipping absent colors. This produces the fixed group order above.

Sort the instructions using each color's position in that priority order as its key. Then reuse the part-one movement loop unchanged.

The priority array can be written explicitly, or derived by keeping red first and reversing the rest:

```rust
let mut order = colors;
order[1..].reverse();
```

Because the array contains `char` values, assigning it copies the array. Reversing the slice of `order` does not change `colors`.

## Counting approach

Instead of storing a sorted instruction vector:

1. Read the input and count occurrences of each color using six counters.
2. Process those counters in `r, v, b, g, y, o` order.
3. Skip any color whose count is zero.
4. For each nonempty group, calculate the first move normally. Every remaining instruction in that group contributes six moves.
5. Update the current position to that group's color.

For a nonempty group with `count` instructions:

```text
group distance = first-move distance + (count - 1) * colors.len()
```

Skipping empty groups before this calculation also avoids subtracting one from a zero unsigned count.

There is no need to construct the rearranged program or simulate every repeated instruction.

### Example: `rybryb`

There are two instructions each for red, blue, and yellow. The effective order is `rrbbyy`:

| Group | Movement | Distance |
| --- | --- | --- |
| Red | 6 + 6 | 12 |
| Blue | 4 + 6 | 10 |
| Yellow | 4 + 6 | 10 |
| **Total** | | **32** |

## Complexity

Let `n` be the number of instructions and `k` the number of colors. Here, `k = 6` is fixed.

| Approach | Time | Extra storage beyond the input string |
| --- | --- | --- |
| Sort instructions, then simulate | O(n log n) worst-case upper bound | O(n) |
| Count colors, then process groups | O(n + k), which is O(n) here | O(k), which is O(1) here |

The sorting bound is a general upper bound, not a prediction of actual runtime. Adaptive sorting implementations can do better with only a few distinct keys. Each priority lookup and each color-wheel scan examines at most six entries, so those operations are constant-time for this puzzle.

Counting is not O(1) time overall: every input instruction must still be read. Only processing the six counters is constant-time.

Also, `fs::read_to_string` retains the original input in O(n) memory in either version. Counting uses O(1) **additional** storage; the whole program would still use O(n) memory while keeping that string.

## Results and trade-off

The input contains 982 instructions:

- Part one: **3645**.
- Part two: **5887**.

Both Rust outputs were checked through `devenv shell` against independent simulations. The part-two check selected the farthest available instruction at every step without sorting.

Sorting was a small, readable change that reused the working part-one loop. Counting avoids the sorted vector and has a linear-time bound, but either approach is sufficient for this input size.

The counting implementation has not been added or benchmarked. Results have not been checked against the puzzle website.
