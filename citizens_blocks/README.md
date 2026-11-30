# Multi-agent planning with centralized conflict resolution

## Lab Overview

This lab is a 30x30 game board. There are boxes and people. A person is called a Citizen. The goal is for each citizen to find a path to push a box to any of the board's edges. The game is represented by a snapshot of the world for each turn. After enough turns if all the boxes are against a wall the game is over.

The original game is a reactive, greedy multi-agent heuristic using shortest-path walking. It is not a complete puzzle solver and may not finish.

The algorithm uses greedy box pushing with breadth-first search for walking. It finds a shortest walking route in the current snapshot. It chooses a plan using a scoring system, lowest score wins which is the choice of the direction to walk/push. It keeps the existing pushing direction when feasible rather than calculating a new score to reduce direction switching.

Each citizen only knows its next move, walk or push. It observes the updated world each turn and repeats the process. If no box exists to push it enters a "wandering" mode where it moves away from unfinished boxes to reduce interference to other citizens.

## Implement a feature, L shaped pieces and multi-agent coordination

The feature in `.tickets/new-l-shape-block-with-speech.md` asks for two things.

1. A new block shape which requires 2 or more Citizens to push
2. Citizens can speak to others using the English language

The implementation preserves BFS but introduces multi-cell geometry, deterministic team and contact assignments, a speech-driven readiness state machine and simultaneous collision resolution.

This algorithm chooses the first feasible direction rather than the lowest walk/push score as in the original. Citizens not assigned to an L shape are assigned distinct unfinished single-cell boxes using a Manhattan distance greedy algorithm to assign nearby single-cell boxes in citizen ID order.

Each citizen now runs a small finite-state protocol with a team member. Messages identify the recipient, piece, direction, attempt number, and pushing positions. Citizens can walk toward their positions while negotiating.

An important distinction: speech does not discover the teams or negotiate the destination.
Every citizen independently calculates those assignments from the same whole-world
snapshot. Speech confirms participation and readiness for the already-calculated plan.

### A table comparing the different decision strategies in each version

Note that the feature's single-cell strategy is **less forward-looking** than the original.

| Decision | Original | Feature |
| --- | --- | --- |
| Box ownership | Permanent citizen-to-box mapping | Reassigned among available citizens |
| Direction selection | Minimize walking distance plus pushes | Keep previous direction, otherwise first feasible direction |
| Obstacle lookahead | Check entire corridor to wall | Check only the next box destination |
| Walking | BFS | BFS |
| Turn model | Sequential | Simultaneous |

## Running

The original is run with `python main.py --fps 15` or omit the fps param to run slower. The feature is run with `python agent-coordination.py --fps 15`. Each version is not guaranteed to have a solvable board.

### Rust port of the original

From the repository root, run:

```sh
devenv shell -- cargo run --manifest-path citizens_blocks/Cargo.toml -- --fps 15
```

The Rust port preserves `main.py`'s single-cell boxes, permanent box ownership,
sequential turns, BFS walking, greedy walk-plus-push scoring, persistent push
directions, and finished-citizen wandering. It does not include the L-shape or
speech feature from `agent-coordination.py`. Random starting boards are sampled
independently; Rust and Python do not share a random-number sequence.

Options match the original: `--fps` (default `2`), `--max-steps` (default `2000`),
and `--no-color`. Use `--help` for usage. FPS must be positive and finite, with a
frame interval that fits Rust's timer. Colors are enabled only for terminal stdout.
Ctrl-C stops the game, restores the cursor, and prints the final round count.
As in Python, disabling colors does not disable cursor-control escape sequences.
The original heuristic can still stall or reach the step limit without winning.

Run the Rust tests with:

```sh
devenv shell -- cargo test --manifest-path citizens_blocks/Cargo.toml
```
