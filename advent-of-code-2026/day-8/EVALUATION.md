# Day 8 evaluation

## What the pair implemented

Lee wrote the Rust implementation with agent guidance, concrete traces, and code snippets.

- **Part one:** an append-only `Vec<u8>` simulation under an ASCII assumption. Each step copies a slice, reverses the copy, and appends it. A `while` loop stops when the sequence contains the entire password, which is then sliced and printed.
- **Part two:** after the much larger start position made explicit construction impractical, the pair replaced letter generation with numeric length counting and backward position tracing. They developed this incrementally: locate one position’s creation step, calculate one backward jump, repeat until reaching the seed, then resolve every password position.

The current `src/main.rs` uses the real seed, the original start plus `100000000000000`, and a 16-letter password. It retains commented simulation code and prints backward jumps. Step discovery still counts lengths forward; it does not use binary search or a closed-form lookup.

## Core concept and invariant

The algorithm answers queries about an implicit sequence instead of constructing that sequence.

Using one-based positions, step `n` copies source positions `n` through `2n - 1`. If its appended block starts at `b`, destination position `p` copies source position:

`(2n - 1) - (p - b)`

**Invariant:** the letter at the current traced position equals the letter at the originally requested password position. Each jump moves to an earlier position, eventually reaching the seed. Only numeric tracing state and the output password are needed, rather than storage for the expanded sequence.

## Learning evidenced in the session

- **Stopping conditions:** Lee initially tried a fixed range. The pair distinguished iteration count from accumulated length and used a length-controlled `while` loop.
- **Rust operations:** questions covered `Vec<char>` versus UTF-8 storage, `Clone` versus `Copy`, slice syntax, and why in-place `reverse()` returns `()` rather than a reversed vector. Lee subsequently reported the simulation working.
- **Positions versus contents:** Lee initially reversed position labels and mixed source and destination boundaries. Concrete tables separated fixed slots from reversed copied letters; Lee explicitly identified that misunderstanding afterward.
- **Simulated state:** Lee asked what `simulated_length` represented and briefly proposed letter frequencies. The explanation distinguished hypothetical sequence length from stored letters and frequencies from positional provenance.
- **Step versus position:** position 10 was initially interpreted as a step rearranging ten characters. A trace showed step 3 appending positions 9–11. Lee then reported seeing the pattern and later described reducing large positions through repeated jumps.

These observations show progress with assistance, not independently demonstrated reconstruction or mastery.

## Verification and limits

Lee reported the part-one example working and explicitly confirmed acceptance of the real part-one submission. Lee also reported the small backward-tracing example working and later referred to the program’s printed jumps. The loaded history contains no explicit part-two acceptance or final password output.

This evaluation reviewed the session and current files only; no compilation, tests, or execution were performed, and source code was not changed.
