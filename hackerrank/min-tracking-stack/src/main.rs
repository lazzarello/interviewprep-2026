use std::io::{self, BufRead};

/*
 * Complete the 'processCouponStackOperations' function below.
 *
 * The function is expected to return an INTEGER_ARRAY.
 * The function accepts STRING_ARRAY operations as parameter.
 */

fn processCouponStackOperations(operations: &[String]) -> Vec<i32> {
    let mut stack: Vec<(i32, i32)> = Vec::new();
    let mut output: Vec<i32> = Vec::new();
    for operation in operations {
        if let Some(number) = operation.strip_prefix("push ") {
            let value = number.parse::<i32>().unwrap();
            let minimum = match stack.last() {
                Some(&(_, previous_min)) => value.min(previous_min),
                None => value,
            };
            stack.push((value, minimum));
        } else {
            match operation.as_str() {
                "pop" => {
                    stack.pop().expect("stack is empty");
                }
                "top" => {
                    if let Some(&(value, _)) = stack.last() {
                        output.push(value);
                    }
                }
                "getMin" => {
                    if let Some(&(_, min)) = stack.last() {
                        output.push(min);
                    }
                }
                _ => {}
            }
        }
    }
    output
}

fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let operations_count = stdin_iterator
        .next()
        .unwrap()
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();

    let mut operations: Vec<String> = Vec::with_capacity(operations_count as usize);

    for _ in 0..operations_count {
        let operations_item = stdin_iterator.next().unwrap().unwrap();
        operations.push(operations_item);
    }

    let result = processCouponStackOperations(&operations);

    for i in 0..result.len() {
        print!("{}", result[i]);

        if i != result.len() - 1 {
            println!();
        }
    }

    println!();
}
