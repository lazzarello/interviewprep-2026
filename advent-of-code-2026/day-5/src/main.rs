use std::collections::HashSet;

use crate::Button::{Append, Bksp, Divisor, Multiply, Oct, Replace};

enum Button {
    Append(u64),
    Multiply(u64),
    Divisor(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

/*
button rules:
[A] = AA, if screen value = [3], [3] updates screen value to [33]
[*A] = A*A, if screen value = [3], [*3] updates screen value to [9]
[/A] = A/A, if screen value = [3], [/3] update  screen value to [1]
[A->B] = A swap B, if screen value = 3, [3->4] updates screen value to 4
[oct] = convert to octal.
[bksp] = delete last value of screen by dividing by 10
*/
fn apply_button(button: &Button, value: u64) -> u64 {
    let candidate = match button {
        Replace(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<u64>()
            .expect("replacement result does not fit in u64"),
        Multiply(a) => value * *a,
        Divisor(a) => value / *a,
        Append(a) => format!("{value}{a}")
            .parse::<u64>()
            .expect("appended number does not fit in u64"),
        Oct => format!("{value:o}")
            .parse::<u64>()
            .expect("octal digits do not fit in u64"),
        Bksp => value / 10,
    };

    if candidate > 9999 { value } else { candidate }
}
fn main() {
    let mut results: HashSet<u64> = HashSet::from([0]);
    let mut current_layer: HashSet<u64> = HashSet::from([0]);
    // [9] [*9] [/2] [1->9] [oct] [bksp]
    /*
    let available_buttons: Vec<Button> =
        vec![Append(9), Multiply(9), Divisor(2), Replace(1, 9), Oct, Bksp];
    */
    // puzzle input
    let available_buttons: Vec<Button> = vec![
        Multiply(7),
        Multiply(8),
        Bksp,
        Replace(0, 1),
        Replace(1, 9),
        Oct,
        Append(8),
        Divisor(2),
        Append(9),
    ];

    // for _ in 0..3 {
    while !current_layer.is_empty() {
        // Create a new layer for each round
        let mut next_layer: HashSet<u64> = HashSet::new();
        for value in current_layer {
            // borrow the vector to reuse buttons for every value
            for button in &available_buttons {
                let result = apply_button(button, value);
                // HashSet::insert returns true when a number is new and false if it exists
                if results.insert(result) {
                    next_layer.insert(result);
                }
            }
        }
        current_layer = next_layer;
    }
    let total: u64 = results.iter().sum();
    println!("Sum of reachable numbers: {total}");
}
