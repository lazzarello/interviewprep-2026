use rand::seq::SliceRandom;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{self, IsTerminal, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const W: i32 = 30;
const H: i32 = 30;
const PEOPLE: usize = 5;
const BOXES: usize = 5;
const COLORS: [u8; 5] = [39, 207, 82, 214, 141];
type Point = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Up,
    Left,
    Right,
    Down,
}

const ORDER: [Move; 4] = [Move::Up, Move::Left, Move::Right, Move::Down];

impl Move {
    fn backwards(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
        }
    }
}

fn add((x, y): Point, direction: Move) -> Point {
    match direction {
        Move::Up => (x, y - 1),
        Move::Left => (x - 1, y),
        Move::Right => (x + 1, y),
        Move::Down => (x, y + 1),
    }
}

fn inside((x, y): Point) -> bool {
    (0..W).contains(&x) && (0..H).contains(&y)
}

fn wall((x, y): Point) -> bool {
    x == 0 || x == W - 1 || y == 0 || y == H - 1
}

fn find_path(start: Point, end: Point, things: &HashSet<Point>) -> Option<Vec<Move>> {
    if start == end {
        return Some(Vec::new());
    }
    if things.contains(&end) {
        return None;
    }
    let mut queue = VecDeque::from([start]);
    let mut seen = HashSet::from([start]);
    let mut previous = HashMap::new();
    while let Some(point) = queue.pop_front() {
        for direction in ORDER {
            let next = add(point, direction);
            if !inside(next) || things.contains(&next) || !seen.insert(next) {
                continue;
            }
            previous.insert(next, (point, direction));
            if next == end {
                let mut path = Vec::new();
                let mut here = next;
                while here != start {
                    let (before, how) = previous[&here];
                    path.push(how);
                    here = before;
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(next);
        }
    }
    None
}

#[derive(Debug)]
struct Citizen {
    id: usize,
    pos: Point,
    box_id: usize,
    push_way: Option<Move>,
}

impl Citizen {
    fn new(id: usize, pos: Point) -> Self {
        Self {
            id,
            pos,
            box_id: id,
            push_way: None,
        }
    }

    // Immutable slices are this citizen's world snapshot, excluding itself from others.
    fn step(&mut self, boxes: &[Point], others: &[Point]) -> Move {
        let target = boxes[self.box_id];
        let blocks: HashSet<_> = boxes.iter().copied().collect();
        let people: HashSet<_> = others.iter().copied().collect();
        if wall(target) {
            self.push_way = None;
            return ORDER
                .into_iter()
                .enumerate()
                .filter_map(|(rank, direction)| {
                    let next = add(self.pos, direction);
                    if !inside(next) || blocks.contains(&next) || people.contains(&next) {
                        return None;
                    }
                    let away = boxes
                        .iter()
                        .filter(|&&point| !wall(point))
                        .map(|&(x, y)| (next.0 - x).abs() + (next.1 - y).abs())
                        .min()
                        .unwrap_or(0);
                    let edge = next.0.min(W - 1 - next.0).min(next.1).min(H - 1 - next.1);
                    Some(((-away, edge, rank), direction))
                })
                .min_by_key(|&(score, _)| score)
                .map_or(Move::Up, |(_, direction)| direction);
        }

        let clear = |direction: Move| {
            let behind = add(target, direction.backwards());
            if !inside(behind) || blocks.contains(&behind) {
                return false;
            }
            let mut point = add(target, direction);
            while inside(point) {
                if blocks.contains(&point) {
                    return false;
                }
                if wall(point) {
                    return true;
                }
                point = add(point, direction);
            }
            false
        };
        let mut blocked = blocks.union(&people).copied().collect::<HashSet<_>>();
        blocked.remove(&self.pos);
        let route =
            |direction: Move| find_path(self.pos, add(target, direction.backwards()), &blocked);

        if let Some(direction) = self.push_way
            && clear(direction)
            && let Some(path) = route(direction)
        {
            return path.first().copied().unwrap_or(direction);
        }

        let mut best = None;
        for direction in ORDER {
            if !clear(direction) {
                continue;
            }
            let Some(path) = route(direction) else {
                continue;
            };
            let pushes = match direction {
                Move::Left => target.0,
                Move::Right => W - 1 - target.0,
                Move::Up => target.1,
                Move::Down => H - 1 - target.1,
            };
            let score = path.len() + pushes as usize;
            // Strict comparison preserves the original up/left/right/down tie order.
            if best.is_none_or(|(cost, _, _)| score < cost) {
                best = Some((score, direction, path.first().copied().unwrap_or(direction)));
            }
        }
        if let Some((_, direction, next_move)) = best {
            self.push_way = Some(direction);
            return next_move;
        }

        self.push_way = None;
        ORDER
            .into_iter()
            .find(|&direction| {
                let next = add(self.pos, direction);
                inside(next) && !blocks.contains(&next) && !people.contains(&next)
            })
            .unwrap_or(Move::Up)
    }
}

struct Game {
    blocks: Vec<Point>,
    citizens: Vec<Citizen>,
    tick: i64,
}

impl Game {
    fn new() -> Self {
        let mut places: Vec<_> = (1..H - 1)
            .flat_map(|y| (1..W - 1).map(move |x| (x, y)))
            .collect();
        let (picked, _) = places.partial_shuffle(&mut rand::rng(), PEOPLE + BOXES);
        Self {
            blocks: picked[PEOPLE..].to_vec(),
            citizens: picked[..PEOPLE]
                .iter()
                .enumerate()
                .map(|(id, &pos)| Citizen::new(id, pos))
                .collect(),
            tick: 0,
        }
    }

    fn do_move(&mut self, index: usize, direction: Move) {
        let guy = &self.citizens[index];
        let destination = add(guy.pos, direction);
        let other_people: HashSet<_> = self
            .citizens
            .iter()
            .filter(|other| other.id != guy.id)
            .map(|other| other.pos)
            .collect();
        if !inside(destination) || other_people.contains(&destination) {
            return;
        }
        if let Some(box_id) = self.blocks.iter().position(|&point| point == destination) {
            let next_box = add(destination, direction);
            if !inside(next_box)
                || other_people.contains(&next_box)
                || self.blocks.contains(&next_box)
            {
                return;
            }
            self.blocks[box_id] = next_box;
        }
        self.citizens[index].pos = destination;
    }

    fn step(&mut self) {
        // Commit each move before the next citizen observes the world, as in main.py.
        for index in 0..self.citizens.len() {
            let others: Vec<_> = self
                .citizens
                .iter()
                .filter(|other| other.id != self.citizens[index].id)
                .map(|other| other.pos)
                .collect();
            let wanted = self.citizens[index].step(&self.blocks, &others);
            self.do_move(index, wanted);
        }
        self.tick += 1;
    }

    fn won(&self) -> bool {
        self.blocks.iter().all(|&point| wall(point))
    }

    fn draw(&self, color: bool) -> String {
        let people: HashMap<_, _> = self.citizens.iter().map(|guy| (guy.pos, guy)).collect();
        let blocks: HashSet<_> = self.blocks.iter().copied().collect();
        let border_cell = paint("██", "\x1b[38;5;240m", color);
        let border = border_cell.repeat((W + 2) as usize);
        let mut lines = vec![border.clone()];
        for y in 0..H {
            let mut row = border_cell.clone();
            for x in 0..W {
                let cell = if let Some(guy) = people.get(&(x, y)) {
                    let code = format!("\x1b[1m\x1b[38;5;{}m", COLORS[guy.id % COLORS.len()]);
                    paint("🧙", &code, color)
                } else if blocks.contains(&(x, y)) {
                    paint("📦", "\x1b[1m\x1b[38;5;220m", color)
                } else {
                    paint("· ", "\x1b[2m", color)
                };
                row.push_str(&cell);
            }
            row.push_str(&border_cell);
            lines.push(row);
        }
        lines.push(border);
        lines.join("\n")
    }
}

fn paint(text: &str, code: &str, color: bool) -> String {
    if color {
        format!("{code}{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

const USAGE: &str = "Usage: citizens_blocks [--fps NUMBER] [--max-steps INTEGER] [--no-color]\n\
    Defaults: --fps 2 --max-steps 2000\n\
    -h, --help  Show this help";

struct Args {
    frame_time: Duration,
    max_steps: i64,
    no_color: bool,
}

impl Args {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Option<Self>, String> {
        let mut fps = 2.0_f64;
        let mut max_steps = 2000;
        let mut no_color = false;
        while let Some(arg) = args.next() {
            let (flag, inline) = arg
                .split_once('=')
                .map_or((arg.as_str(), None), |(k, v)| (k, Some(v)));
            match flag {
                "-h" | "--help" if inline.is_none() => return Ok(None),
                "--no-color" if inline.is_none() => no_color = true,
                "--fps" | "--max-steps" => {
                    let value = inline
                        .map(str::to_owned)
                        .or_else(|| args.next())
                        .ok_or_else(|| format!("{flag} needs a value"))?;
                    if flag == "--fps" {
                        fps = value.parse().map_err(|_| "--fps must be a number")?;
                    } else {
                        max_steps = value
                            .parse()
                            .map_err(|_| "--max-steps must be an integer")?;
                    }
                }
                _ => return Err(format!("unrecognized argument: {arg}")),
            }
        }
        if !fps.is_finite() || fps <= 0.0 {
            return Err("fps has to be finite and above zero".to_owned());
        }
        let frame_time = Duration::try_from_secs_f64(1.0 / fps)
            .map_err(|_| "fps is too small for the frame timer")?;
        Ok(Some(Self {
            frame_time,
            max_steps,
            no_color,
        }))
    }
}

struct CursorGuard;

impl Drop for CursorGuard {
    fn drop(&mut self) {
        let _ = writeln!(io::stdout(), "\x1b[?25h");
    }
}

fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let stopped = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&stopped);
    let main_thread = thread::current();
    ctrlc::set_handler(move || {
        signal.store(true, Ordering::Relaxed);
        main_thread.unpark();
    })?;
    let mut game = Game::new();
    let mut stdout = io::stdout();
    let use_color = !args.no_color && stdout.is_terminal();
    {
        let _cursor = CursorGuard;
        write!(stdout, "\x1b[2J\x1b[?25l")?;
        stdout.flush()?;
        while !stopped.load(Ordering::Relaxed) {
            let started = Instant::now();
            write!(stdout, "\x1b[H{}", game.draw(use_color))?;
            stdout.flush()?;
            if game.won() || game.tick >= args.max_steps {
                break;
            }
            game.step();
            if let Some(left) = args.frame_time.checked_sub(started.elapsed()) {
                thread::park_timeout(left);
            }
        }
    }
    let result = if game.won() { "WIN" } else { "STOPPED" };
    writeln!(stdout, "{result}: rounds={}", game.tick)?;
    Ok(())
}

fn main() -> std::process::ExitCode {
    match Args::parse(std::env::args().skip(1)) {
        Ok(Some(args)) => match run(args) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                std::process::ExitCode::FAILURE
            }
        },
        Ok(None) => {
            println!("{USAGE}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}\n\n{USAGE}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(blocks: &[Point], citizens: &[Point]) -> Game {
        Game {
            blocks: blocks.to_vec(),
            citizens: citizens
                .iter()
                .enumerate()
                .map(|(id, &pos)| Citizen::new(id, pos))
                .collect(),
            tick: 0,
        }
    }

    #[test]
    fn bfs_shortest_path_and_tie_order() {
        assert_eq!(
            find_path((2, 2), (1, 1), &HashSet::new()),
            Some(vec![Move::Up, Move::Left])
        );
        assert_eq!(
            find_path((1, 1), (1, 1), &HashSet::from([(1, 1)])),
            Some(vec![])
        );
        assert_eq!(find_path((1, 1), (2, 1), &HashSet::from([(2, 1)])), None);
        assert_eq!(
            find_path((0, 0), (2, 2), &HashSet::from([(1, 0), (0, 1)])),
            None
        );
        assert_eq!(
            find_path((1, 1), (3, 1), &HashSet::from([(2, 1)])),
            Some(vec![Move::Up, Move::Right, Move::Right, Move::Down])
        );
    }

    #[test]
    fn new_board_has_unique_interior_positions_and_fixed_ownership() {
        let game = Game::new();
        assert_eq!(game.blocks.len(), BOXES);
        assert_eq!(game.citizens.len(), PEOPLE);
        let occupied: HashSet<_> = game
            .blocks
            .iter()
            .copied()
            .chain(game.citizens.iter().map(|guy| guy.pos))
            .collect();
        assert_eq!(occupied.len(), PEOPLE + BOXES);
        assert!(occupied.iter().all(|&point| inside(point) && !wall(point)));
        for (id, guy) in game.citizens.iter().enumerate() {
            assert_eq!((guy.id, guy.box_id, guy.push_way), (id, id, None));
        }
    }

    #[test]
    fn moves_enforce_collisions_but_allow_pushing_any_box() {
        for (blocks, citizens) in [
            (vec![], vec![(0, 0)]),
            (vec![], vec![(2, 2), (1, 2)]),
            (vec![(1, 2), (0, 2)], vec![(2, 2)]),
            (vec![(0, 2)], vec![(1, 2)]),
            (vec![(1, 2)], vec![(2, 2), (0, 2)]),
        ] {
            let mut board = game(&blocks, &citizens);
            board.do_move(0, Move::Left);
            assert_eq!(board.blocks, blocks);
            assert_eq!(
                board.citizens.iter().map(|guy| guy.pos).collect::<Vec<_>>(),
                citizens
            );
        }
        let mut board = game(&[(5, 5), (1, 2)], &[(2, 2)]);
        board.do_move(0, Move::Left);
        assert_eq!(board.blocks, [(5, 5), (0, 2)]);
        assert_eq!(board.citizens[0].pos, (1, 2));
    }

    #[test]
    fn planner_keeps_a_feasible_direction_and_replans_a_blocked_corridor() {
        let mut guy = Citizen::new(0, (9, 10));
        guy.push_way = Some(Move::Right);
        assert_eq!(guy.step(&[(10, 10)], &[]), Move::Right);
        assert_eq!(guy.push_way, Some(Move::Right));
        guy.step(&[(10, 10), (20, 10)], &[]);
        assert_eq!(guy.push_way, Some(Move::Up));
    }

    #[test]
    fn fallback_and_finished_wandering_match_original() {
        let mut guy = Citizen::new(0, (5, 5));
        let blocked_box = [(10, 10), (10, 9), (9, 10), (11, 10), (10, 11)];
        guy.push_way = Some(Move::Up);
        assert_eq!(guy.step(&blocked_box, &[]), Move::Up);
        assert_eq!(guy.push_way, None);
        assert_eq!(
            guy.step(&blocked_box, &[(5, 4), (4, 5), (6, 5), (5, 6)]),
            Move::Up
        );
        guy.push_way = Some(Move::Down);
        assert_eq!(guy.step(&[(0, 10), (10, 10)], &[]), Move::Up);
        assert_eq!(guy.push_way, None);
        assert_eq!(guy.step(&[(0, 10)], &[(5, 4)]), Move::Left);
    }

    #[test]
    fn later_citizens_see_earlier_moves() {
        let mut board = game(&[(0, 5), (29, 5)], &[(2, 0), (3, 0)]);
        board.step();
        assert_eq!(board.citizens[0].pos, (1, 0));
        assert_eq!(board.citizens[1].pos, (2, 0));
        assert_eq!(board.tick, 1);
    }

    #[test]
    fn full_game_matches_python_reference_trace() {
        // These checkpoints were generated by the unchanged original main.py.
        let mut board = game(
            &[(8, 8), (22, 8), (8, 22), (22, 22), (15, 15)],
            &[(7, 7), (23, 7), (7, 23), (23, 23), (15, 16)],
        );
        board.step();
        assert_eq!(board.blocks, [(8, 8), (22, 8), (8, 22), (22, 22), (15, 14)]);
        assert_eq!(
            board.citizens.iter().map(|guy| guy.pos).collect::<Vec<_>>(),
            [(7, 8), (22, 7), (7, 22), (22, 23), (15, 15)]
        );
        assert_eq!(
            board
                .citizens
                .iter()
                .map(|guy| guy.push_way)
                .collect::<Vec<_>>(),
            [
                Some(Move::Up),
                Some(Move::Right),
                Some(Move::Down),
                Some(Move::Right),
                Some(Move::Up)
            ]
        );
        while !board.won() && board.tick < 40 {
            board.step();
        }
        assert!(board.won());
        assert_eq!(board.tick, 15);
        assert_eq!(board.blocks, [(8, 0), (29, 8), (8, 29), (29, 22), (15, 0)]);
        assert_eq!(
            board.citizens.iter().map(|guy| guy.pos).collect::<Vec<_>>(),
            [(5, 0), (29, 12), (4, 29), (29, 26), (15, 1)]
        );
    }

    #[test]
    fn drawing_has_original_border_glyphs_and_optional_color() {
        let board = game(&[(2, 1)], &[(1, 1)]);
        let plain = board.draw(false);
        assert_eq!(plain.lines().count(), (H + 2) as usize);
        assert_eq!(plain.lines().next().unwrap(), "██".repeat((W + 2) as usize));
        assert!(plain.contains("🧙📦"));
        assert!(!plain.contains('\x1b'));
        let colored = board.draw(true);
        assert!(colored.contains("\x1b[1m\x1b[38;5;39m🧙\x1b[0m"));
        assert!(colored.contains("\x1b[1m\x1b[38;5;220m📦\x1b[0m"));
    }

    #[test]
    fn cli_defaults_options_and_invalid_values() {
        fn parse(args: &[&str]) -> Result<Option<Args>, String> {
            Args::parse(args.iter().map(|s| s.to_string()))
        }
        let defaults = parse(&[]).unwrap().unwrap();
        assert_eq!(defaults.frame_time, Duration::from_millis(500));
        assert_eq!(defaults.max_steps, 2000);
        assert!(!defaults.no_color);
        let custom = parse(&["--fps=20", "--max-steps", "-1", "--no-color"])
            .unwrap()
            .unwrap();
        assert_eq!(custom.frame_time, Duration::from_millis(50));
        assert_eq!(custom.max_steps, -1);
        assert!(custom.no_color);
        assert!(parse(&["--help"]).unwrap().is_none());
        for args in [
            vec!["--fps", "0"],
            vec!["--fps=-1"],
            vec!["--fps=NaN"],
            vec!["--fps=inf"],
            vec!["--fps=1e-300"],
            vec!["--fps"],
            vec!["--max-steps=x"],
            vec!["--no-color=true"],
            vec!["--unknown"],
        ] {
            assert!(parse(&args).is_err(), "{args:?}");
        }
    }
}
