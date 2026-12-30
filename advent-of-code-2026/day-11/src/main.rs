use crate::{
    Condition::{GreaterThan, LessThan},
    Instruction::{Add, Subtract},
};
use core::num;
use std::fs::{self, read_to_string};

enum Instruction {
    Add(i64),
    Subtract(i64),
}

enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

fn condition_matches(condition: &Condition, value: i64) -> bool {
    match condition {
        LessThan(a) => value < *a,
        GreaterThan(a) => value > *a,
    }
}

fn apply_instruction(instruction: &Instruction, value: i64) -> i64 {
    match instruction {
        Add(a) => value + *a,
        Subtract(a) => *a - value,
    }
}

fn undo_instruction(instruction: &Instruction, value: i64) -> i64 {
    match instruction {
        Add(a) => value - *a,
        Subtract(a) => *a - value,
    }
}

fn undo_interval(instruction: &Instruction, interval: (i64, i64)) -> (i64, i64) {
    let (lo, hi) = interval;
    // acc = acc + x to get output interval [lo - x, hi - x]
    // acc = x - acc to get output interval [x - hi, x - lo]
    match instruction {
        Add(x) => (lo - *x, hi - *x),
        Subtract(x) => (*x - hi, *x - lo),
    }
}

fn trim(interval: (i64, i64), condition: &Condition) -> Option<(i64, i64)> {
    let (lo, hi) = interval;
    let (new_lo, new_hi) = match condition {
        LessThan(target) => (lo, hi.min(*target - 1)),
        GreaterThan(target) => (lo.max(*target + 1), hi),
    };
    if new_lo <= new_hi {
        Some((new_lo, new_hi))
    } else {
        None
    }
}

fn parse_condition(text: &str) -> Condition {
    if let Some((_acc, a)) = text.split_once(" < ") {
        Condition::LessThan(a.parse::<i64>().expect("invalid threshold"))
    } else if let Some((_acc, a)) = text.split_once(" > ") {
        Condition::GreaterThan(a.parse::<i64>().expect("invalid threshold"))
    } else {
        panic!("unexpected comparison operator")
    }
}

fn line_parser(line: &str) -> (Instruction, Option<Condition>) {
    // line splitting
    let mut operator = ""; // the operator extracted from the split
    // I need some splitting logic and option logic
    let (arithmetic_text, condition_text) = match line.split_once(" if ") {
        Some((arithmetic_text, condition_text)) => (arithmetic_text, Some(condition_text)),
        None => (line, None),
    };
    if arithmetic_text.contains("acc +") {
        operator = "+";
    } else if arithmetic_text.contains(" - acc") {
        operator = "-";
    }

    let condition = condition_text.map(parse_condition);

    let a = arithmetic_text
        .split_whitespace()
        .find_map(|word| word.parse::<i64>().ok())
        .expect("instruction must contain an integer"); // the numeric value extracted from the split
    //
    match operator {
        // hmmm, maybe don't apply the instruction here, just return it?
        "+" => (Add(a), condition),
        "-" => (Subtract(a), condition),
        _ => panic!("unknown operator: {operator}"),
    }
}

fn merge_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut merged: Vec<(i64, i64)> = Vec::new();
    intervals.sort_unstable();
    for interval in intervals {
        if let Some(last) = merged.last_mut() {
            if interval.0 <= last.1 + 1 {
                last.1 = last.1.max(interval.1);
                continue;
            };
        };
        merged.push(interval);
    }
    merged
}

fn main() {
    let input = read_to_string("src/input.txt").expect("cannot read input");
    // let mut candidates: i64 = 2026;
    let mut candidates: Vec<(i64, i64)> = vec![(2026, 2026)];
    for (i, line) in input.lines().rev().enumerate() {
        let mut next_candidates: Vec<(i64, i64)> = Vec::new();
        for &value in &candidates {
            // convience alias to surpress compiler errors during work
            let (instruction, condition) = line_parser(line);
            let before = undo_interval(&instruction, value);
            // print!("Check {i} accepts {candidates:?} candidate outputs and inputs");

            match &condition {
                Some(condition) => {
                    if let Some(kept) = trim(before, condition) {
                        next_candidates.push(kept);
                    }
                    let opposite = match condition {
                        LessThan(t) => GreaterThan(*t - 1),
                        GreaterThan(t) => LessThan(*t + 1),
                    };

                    if let Some(kept) = trim(value, &opposite) {
                        next_candidates.push(kept);
                    }
                }
                None => next_candidates.push(before),
            }
            // println!(" {candidates:?}");
        }
        candidates = merge_intervals(next_candidates);
    }
    // assert_eq!(candidates, 3545);
    let mut num_candidates = 0_i64;
    for &(lo, hi) in &candidates {
        num_candidates += hi - lo + 1;
    }
    println!("There are {num_candidates} candidates that could produce output 2026");
}
