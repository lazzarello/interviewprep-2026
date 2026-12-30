# Day 1 evaluation

## Implementation and approach

Lee identified the puzzle as number-frequency counting and proposed counting IDs,
sorting by frequency, selecting three, and multiplying their IDs. The agent
initially supplied a complete implementation; Lee reset it and requested guided,
step-by-step work instead.

The pair built from the ticket's example array to file input:
`fs::read_to_string` → `.lines()` → parsing `u64` values → `Vec<u64>`.
A `HashMap<u64, usize>` stores counts; its entries become `(ID, count)` tuples in
a vector. Part one sorted counts descending with `Reverse`; part two sorts them
ascending. Lee correctly proposed removing `Reverse` for part two.

At Lee's request, the agent extracted calculation/formatting into a testable
function and added an exact-output example test. The agent later implemented the
part-two change and updated that test. The current source contains
`bottom_three_output` and the part-two test, rather than both versions.

## Core concept and invariant

After processing any prefix of the input, each stored count equals the number of
occurrences of its ID in that prefix. `.entry(id).or_insert(0)` supplies the
initial count only for a missing ID; incrementing through the returned mutable
reference accounts for the current occurrence.

Sorting by the **count**, while keeping each ID attached, places the desired three
entries first. The product starts at `1`; after each multiplication it equals the
product of the selected IDs processed so far—not their frequencies.
For `n` input values and `k` distinct IDs, expected counting plus sorting time is
`O(n + k log k)`. The current implementation retains the input string and vector,
as well as the frequency data; it is not a streaming reader.

## Learning evidenced in the session

- **Map defaults and mutable references:** Lee questioned why zero was needed
  when every input item exists. A first-occurrence/repeated-occurrence trace
  distinguished a missing map entry from an input value. Lee explicitly said
  they understood. The code increments the stored count through `*count`.
- **Tuples and sorting:** Lee chose `sort_by_key` but initially used `[1]` on a
  tuple. Guidance introduced `.1` for counts and descending order with `Reverse`;
  the later code uses both correctly.
- **Multiplication initialization:** Lee's range indexing and `.0` access were
  correct, but a product initialized to zero stayed zero. After the explanation,
  the code was changed to start at one.
- **Iterators versus destructuring:** Lee adopted `.iter().take(3)` after asking
  about an indexing warning. A later attempt to destructure that iterator as
  `(first.0, second.0, third.0)` prompted clarification: an iterator is not a tuple,
  and field access is not a binding name. The corrected code extracts three IDs
  explicitly; Lee acknowledged the distinction.

File reading/parsing, `format!` versus `println!`, and block comments were also
explained on request. These exchanges show guided exposure, not independent
mastery. No unaided reconstruction is recorded.

## Recorded verification

The session shows passing example tests for part one (`186276`) and part two
(`193050`), plus passing formatting and Clippy checks. Independent Python recounts
and Rust runs agreed on the local input's 1,983 IDs:

- Most frequent: `530 × 575 × 425 = 129518750`.
- Least frequent: `380 × 767 × 977 = 284756420`.

Both recounts checked that no frequency tie crossed the third-place cutoff.
Website acceptance was not shown. The current code assumes at least three
distinct IDs and does not specify tie-breaking at that cutoff. No checks were
rerun for this documentation-only evaluation.
