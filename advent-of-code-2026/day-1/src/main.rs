use std::{collections::HashMap, fs};
/*
Read the contents of a file as a string, parse its lines into numbers.
Create a HashMap to hold word (number) frequencies.
Count each ID, inserting zero when absent and incrementing its count through a mutable reference
Collect (ID, count) into a vector, sort it by count ascending.
Take the first three tuples and multiply the IDs of each.
Output the answer.
*/
fn main() {
    let contents = fs::read_to_string("src/input.txt").expect("could not read input.txt");
    println!("Read {} bytes", contents.len());
    let input: Vec<u64> = contents
        .lines()
        .map(|line| line.parse::<u64>().expect("invalid ID"))
        .collect();

    println!("{}", bottom_three_output(input));
}

fn bottom_three_output(input: Vec<u64>) -> String {
    // create a mutable map
    let mut frequencies: HashMap<u64, usize> = HashMap::new();
    for id in input {
        // find the count value for the current number or insert the number with a count of 0.
        let count = frequencies.entry(id).or_insert(0);
        *count += 1
    }
    let mut ranked: Vec<(u64, usize)> = frequencies.into_iter().collect();
    ranked.sort_by_key(|entry| entry.1);
    let mut product = 1;
    for entry in ranked.iter().take(3) {
        product *= entry.0;
    }
    let (first, second, third) = (ranked[0].0, ranked[1].0, ranked[2].0);
    format!("Bottom three least frequent {first} * {second} * {third} = {product:?}")
}

#[cfg(test)]
mod tests {
    use super::bottom_three_output;

    #[test]
    fn ticket_example_outputs_bottom_three_ids_and_product() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(
            bottom_three_output(input),
            "Bottom three least frequent 55 * 45 * 78 = 193050"
        );
    }
}
