# Day 12: Pairing Evaluation

Based on the loaded human–agent session and the current Day 12 files.

## 1. Implementation and approach

The pair built a standard-library Rust solver, starting with one mundane room and earlier days’ grid/BFS patterns. They connected two rooms, assembled the example maze, then represented doorways as weighted graph nodes. Dijkstra searched internal distance edges and one-step connections between rooms. Literal expansion and BFS became correctness references, not the final scaling strategy.

They progressed to bottom-up summaries, extracted `build_graph` and `summarize_exits`, and parsed `src/input.txt` into layout/board dictionaries. Real-input adaptation derived coordinates from diagram dimensions for 36 room types with 19×19 diagrams.

The agent supplied substantial algorithmic direction and some code. Lee adapted loops, debugged with guidance, and performed the function extractions; this was a guided solution.

## 2. Core concept and invariant

Replace a region’s interior with exact shortest distances between retained openings: `Some(distance)` or `None` for an unreachable pair.

Four-opening compression requires a checked property, not a general maze rule: **every non-middle boundary opening must be unable to reach any other boundary opening within its region**. Those components cannot support passage through the region. `summarize_exits` checks this before retaining middle left/right/top/bottom openings.

Each pass reads all types at one depth and produces a fresh dictionary for the next, never mixing generations. Graph sizes stay bounded while weights describe larger interiors. Nine passes from mundane tables cover the initial recursive deployment plus eight expansions; the result is uppercase `T`, left to right.

## 3. Difficulties worked through and demonstrated progress

- **Representations and coordinates:** Lee initially needed help distinguishing room names, floor tiles, local coordinates, and graph node IDs. Lee correctly derived room B’s global top doorway as `(0, 7)` and later distinguished the expanded graph from the expanded literal maze.
- **Costs and graph updates:** Lee initially included room A’s interior in the boundary cost, then correctly identified that crossing between touching doorways remains one step even if internal travel changes. Guided corrections addressed updating the neighbor’s distance and queuing it.
- **Rust types and control flow:** Questions covered map-versus-number comparisons, `Option<&usize>` versus `Option<usize>`, tuple destructuring, `.copied()`, block expressions versus early `return`, and inner-loop `continue`. Lee applied corrections but repeatedly needed syntax reminders and requested a later Rust logic tutorial; unaided recall is not established.
- **State and ownership:** Repeated cumulative minima initially looked like tied routes. Lee worked through accumulator scope, extracted both graph-building and summarization functions, changed owned `tables` to a borrow after later uses were pointed out, and reported passing refactor assertions.

## Evidence and limits

Recorded tool runs showed BFS and graph searches agreeing on the example’s 40-step zero-expansion and 222-step one-expansion results. A generated 25×25 maze was checked against all 625 example tiles. Lee reported the nine-pass example result matching the README’s 19,472,200 and reported a real-input round-nine result of **835352787954866**. Explicit puzzle-site acceptance is not recorded.

Current boundary safety assertions remain active; earlier example/reference code is largely commented out. This documentation task did not rerun the program. Applied learning with assistance is evidenced, not mastery or independent reconstruction. Holiday breaks and elapsed days are not ability measures.
