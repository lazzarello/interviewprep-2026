use std::collections::HashMap;
use std::fs;

use crate::Instruction::{Between, Known, Offset};

enum Instruction {
    Known(i64, i64),
    Offset(String, i64, i64),
    Between(String, String),
}

struct Equation {
    coefficients: HashMap<String, i64>,
    rhs: (i64, i64),
}

fn to_equation(name: &str, rule: &Instruction) -> Equation {
    let mut coefficients = HashMap::from([(name.to_string(), 1)]);
    let rhs = match rule {
        Known(x, y) => (*x, *y),
        Offset(base_name, dx, dy) => {
            *coefficients.entry(base_name.clone()).or_default() -= 1;
            (*dx, *dy)
        }
        Between(name_a, name_b) => {
            coefficients.insert(name.to_string(), 2);
            // Add each term: the same name can occur more than once in a rule.
            *coefficients.entry(name_a.clone()).or_default() -= 1;
            *coefficients.entry(name_b.clone()).or_default() -= 1;
            (0, 0)
        }
    };
    coefficients.retain(|_, coefficient| *coefficient != 0);
    Equation { coefficients, rhs }
}

// shortcut: checked i64 arithmetic fits this puzzle; use big integers if larger systems overflow.
fn add_equations(left: &Equation, right: &Equation) -> Equation {
    let mut coefficients = left.coefficients.clone();

    for (name, coefficient) in &right.coefficients {
        let entry = coefficients.entry(name.clone()).or_default();
        *entry = entry
            .checked_add(*coefficient)
            .expect("equation coefficient overflow");
    }
    coefficients.retain(|_, coefficient| *coefficient != 0);
    Equation {
        coefficients,
        rhs: (
            left.rhs
                .0
                .checked_add(right.rhs.0)
                .expect("equation RHS overflow"),
            left.rhs
                .1
                .checked_add(right.rhs.1)
                .expect("equation RHS overflow"),
        ),
    }
}

fn scale_equation(equation: &Equation, factor: i64) -> Equation {
    let mut coefficients = equation.coefficients.clone();

    for coefficient in coefficients.values_mut() {
        *coefficient = coefficient
            .checked_mul(factor)
            .expect("equation coefficient overflow");
    }
    coefficients.retain(|_, coefficient| *coefficient != 0);
    Equation {
        coefficients,
        rhs: (
            equation
                .rhs
                .0
                .checked_mul(factor)
                .expect("equation RHS overflow"),
            equation
                .rhs
                .1
                .checked_mul(factor)
                .expect("equation RHS overflow"),
        ),
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let mut a = a.checked_abs().expect("equation coefficient overflow");
    let mut b = b.checked_abs().expect("equation coefficient overflow");
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn simplify_equation(equation: &mut Equation) {
    let mut divisor = gcd(equation.rhs.0, equation.rhs.1);
    for coefficient in equation.coefficients.values() {
        divisor = gcd(divisor, *coefficient);
    }
    // Divide only by a factor common to EVERY term, keeping the equation exact.
    if divisor > 1 {
        for coefficient in equation.coefficients.values_mut() {
            *coefficient /= divisor;
        }
        equation.rhs.0 /= divisor;
        equation.rhs.1 /= divisor;
    }
}

fn resolve_dependencies(
    location_name: &str,
    instruction_map: &HashMap<String, Vec<Instruction>>,
) -> (i64, i64) {
    let mut pivots: HashMap<String, Equation> = HashMap::new();
    // Stable ordering makes the elimination steps reproducible.
    let mut names: Vec<_> = instruction_map.keys().collect();
    names.sort();

    for name in names {
        for rule in &instruction_map[name] {
            let mut equation = to_equation(name, rule);
            simplify_equation(&mut equation);

            loop {
                // Eliminate every other name before the target, so its row isolates it.
                let pivot_name = equation
                    .coefficients
                    .keys()
                    .min_by_key(|name| (name.as_str() == location_name, name.as_str()))
                    .cloned();
                let Some(pivot_name) = pivot_name else {
                    assert_eq!(equation.rhs, (0, 0), "inconsistent instructions");
                    break;
                };

                let Some(pivot) = pivots.get(&pivot_name) else {
                    pivots.insert(pivot_name, equation);
                    break;
                };

                let current_coefficient = equation.coefficients[&pivot_name];
                let pivot_coefficient = pivot.coefficients[&pivot_name];
                let common = gcd(current_coefficient, pivot_coefficient);
                let current_factor = pivot_coefficient / common;
                let pivot_factor = (current_coefficient / common)
                    .checked_neg()
                    .expect("equation coefficient overflow");

                // a*name + ... and b*name + ... cancel as b*current - a*pivot.
                equation = add_equations(
                    &scale_equation(&equation, current_factor),
                    &scale_equation(pivot, pivot_factor),
                );
                simplify_equation(&mut equation);
            }
        }
    }

    let equation = pivots
        .get(location_name)
        .unwrap_or_else(|| panic!("cannot uniquely resolve {location_name}"));
    let coefficient = equation.coefficients[location_name];
    assert_eq!(equation.coefficients.len(), 1);
    assert!(
        equation.rhs.0.checked_rem(coefficient) == Some(0)
            && equation.rhs.1.checked_rem(coefficient) == Some(0),
        "non-integer coordinates for {location_name}"
    );
    (
        equation
            .rhs
            .0
            .checked_div(coefficient)
            .expect("coordinate overflow"),
        equation
            .rhs
            .1
            .checked_div(coefficient)
            .expect("coordinate overflow"),
    )
}

fn parse_instructions(input: &str) -> HashMap<String, Vec<Instruction>> {
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();
    for line in input.lines() {
        let (name, description) = line
            .split_once(" is ")
            .expect("instruction must contain ' is '");
        if let Some(coordinates) = description.strip_prefix("at ") {
            let (x, y) = coordinates
                .split_once(',')
                .expect("coordinates must have ,");
            instructions
                .entry(name.to_string())
                .or_default()
                .push(Known(
                    x.parse::<i64>().expect("invalid coord"),
                    y.parse::<i64>().expect("invalid coord"),
                ));
        } else if let Some(names) = description.strip_prefix("between ") {
            let (a, b) = names.split_once(" and ").expect("between must say ' and '");
            instructions
                .entry(name.to_string())
                .or_default()
                .push(Between(String::from(a), String::from(b)));
        } else {
            let (offsets, dependency) = description
                .split_once(" from ")
                .expect("instruction must contain ' from '");
            let (x, y) = offsets.split_once(',').expect("offsets must contain ','");
            instructions
                .entry(name.to_string())
                .or_default()
                .push(Offset(
                    dependency.to_string(),
                    x.parse::<i64>().expect("invalid offset"),
                    y.parse::<i64>().expect("invalid offset"),
                ));
        }
    }
    instructions
}

fn main() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/input.txt"))
        .expect("cannot read file");
    let instructions = parse_instructions(&input);
    for target in ["SHOVEL", "X"] {
        let (x, y) = resolve_dependencies(target, &instructions);
        println!("{target}: {x},{y}");
    }
}

#[test]
fn known_instruction_becomes_equation() {
    let equation = to_equation("A", &Known(100, 200));

    assert_eq!(
        equation.coefficients,
        HashMap::from([(String::from("A"), 1)])
    );
    assert_eq!(equation.rhs, (100, 200));
}

#[test]
fn offset_instruction_becomes_equation() {
    let equation = to_equation("A", &Offset(String::from("B"), 17, -161));

    assert_eq!(
        equation.coefficients,
        HashMap::from([(String::from("A"), 1), (String::from("B"), -1)])
    );
    assert_eq!(equation.rhs, (17, -161));
}

#[test]
fn between_instruction_becomes_equation() {
    let equation = to_equation("M", &Between(String::from("A"), String::from("B")));

    assert_eq!(
        equation.coefficients,
        HashMap::from([
            (String::from("M"), 2),
            (String::from("A"), -1),
            (String::from("B"), -1)
        ])
    );
    assert_eq!(equation.rhs, (0, 0));
}

#[test]
fn adding_equations_returns_equation() {
    let equation_left = to_equation("A", &Offset(String::from("U"), 3, 5));
    let equation_right = to_equation("U", &Known(17, 35));
    let equation = add_equations(&equation_left, &equation_right);

    assert_eq!(
        equation.coefficients,
        HashMap::from([(String::from("A"), 1)])
    );

    assert_eq!(equation.rhs, (20, 40));
}

#[test]
fn multiplying_equation_returns_scaled_equation() {
    let original = to_equation("A", &Offset(String::from("U"), 3, 5));
    let scaled = scale_equation(&original, -1);

    assert_eq!(
        scaled.coefficients,
        HashMap::from([(String::from("A"), -1), (String::from("U"), 1)])
    );
    assert_eq!(scaled.rhs, (-3, -5));
}

#[test]
fn scaling_by_zero_removes_all_terms() {
    let original = to_equation("A", &Offset(String::from("U"), 3, 5));
    let scaled = scale_equation(&original, 0);
    assert!(scaled.coefficients.is_empty());
    assert_eq!(scaled.rhs, (0, 0));
}

#[test]
fn repeated_names_combine_their_coefficients() {
    let equation = to_equation("M", &Between(String::from("A"), String::from("A")));
    assert_eq!(
        equation.coefficients,
        HashMap::from([(String::from("M"), 2), (String::from("A"), -2)])
    );
    let equation = to_equation("A", &Offset(String::from("A"), 0, 0));
    assert!(equation.coefficients.is_empty());
}

#[test]
fn example_shovel_coordinates() {
    let instructions = parse_instructions(
        "A is at 10606,13707\n\
         B is +17,-161 from A\n\
         C is -91,+60 from D\n\
         E is at 10379,13888\n\
         G is +0,-0 from H\n\
         SHOVEL is between F and C\n\
         F is at 9960,13817\n\
         D is between E and B",
    );
    assert_eq!(
        resolve_dependencies("SHOVEL", &instructions),
        (10185, 13797)
    );
}

#[test]
fn target_can_be_known_while_endpoints_remain_unknown() {
    let instructions = parse_instructions(
        "M is at 10,20\n\
         M is between A and B\n\
         X is between A and B",
    );
    assert_eq!(instructions["M"].len(), 2);
    assert_eq!(resolve_dependencies("X", &instructions), (10, 20));
}

#[test]
fn resolves_offset_and_midpoint_backwards() {
    let instructions = parse_instructions(
        "A is at 10,20\n\
         A is +3,-2 from B\n\
         M is at 8,20\n\
         M is between B and X",
    );
    assert_eq!(resolve_dependencies("X", &instructions), (9, 18));
}

#[test]
fn fractional_intermediate_coordinates_are_not_truncated() {
    let instructions = parse_instructions(
        "A is at 0,0\n\
         B is at 1,1\n\
         M is between A and B\n\
         M is between A and X",
    );
    assert_eq!(resolve_dependencies("X", &instructions), (1, 1));
}

#[test]
#[should_panic(expected = "cannot uniquely resolve X")]
fn rejects_an_undetermined_target() {
    let instructions = parse_instructions("X is +3,+5 from U");
    resolve_dependencies("X", &instructions);
}

#[test]
#[should_panic(expected = "inconsistent instructions")]
fn rejects_conflicting_instructions() {
    let instructions = parse_instructions("A is at 1,2\nA is at 3,4");
    resolve_dependencies("A", &instructions);
}

#[test]
#[should_panic(expected = "non-integer coordinates for X")]
fn rejects_fractional_target_instead_of_rounding() {
    let instructions = parse_instructions(
        "A is at 0,0\n\
         B is at 1,0\n\
         X is between A and B",
    );
    resolve_dependencies("X", &instructions);
}

#[test]
fn real_input_answers() {
    let instructions = parse_instructions(include_str!("input.txt"));
    assert_eq!(
        resolve_dependencies("SHOVEL", &instructions),
        (10599, 11485)
    );
    assert_eq!(resolve_dependencies("X", &instructions), (14464, 16258));
}
