use std::io::{self, BufRead};

/*
 * Complete the 'areBracketsProperlyMatched' function below.
 *
 * The function is expected to return a BOOLEAN.
 * The function accepts STRING code_snippet as parameter.
 */

fn areBracketsProperlyMatched(code_snippet: &str) -> bool {
    let length: usize = code_snippet.len();
    // character set = "(){}[]"
    let pairs = [['(', ')'], ['[', ']'], ['{', '}']];
    let mut openings: Vec<char> = Vec::new();
    if length <= 1000 {
        // validate input as ascii
        if code_snippet.is_ascii() {
            // last in first out stack
            for c in code_snippet.chars() {
                let is_opening = pairs.iter().any(|pair| pair[0] == c);
                if is_opening {
                    openings.push(c);
                } else if let Some(pair) = pairs.iter().find(|pair| pair[1] == c) {
                    if openings.pop() != Some(pair[0]) {
                        return false;
                    }
                }
            }
            openings.is_empty()
        } else {
            println!("Input is not ASCII");
            false
        }
    } else {
        println!("Input must be less than 1001 characters");
        false
    }
}

fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let code_snippet = stdin_iterator.next().unwrap().unwrap();

    let result = areBracketsProperlyMatched(&code_snippet);

    println!("{}", if result { 1 } else { 0 });
}
