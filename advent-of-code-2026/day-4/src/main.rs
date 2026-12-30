use std::fs;

fn fewest_instructions(barcode: &[u8]) -> usize {
    // loop labels rule! Thanks Rust.
    // instruction len is k
    let known_positions: Vec<(usize, u8)> = barcode
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, c)| c != b'?')
        .collect();
    'candidate: for k in 1..=barcode.len() {
        // instructions initialize as unknown
        let mut instructions = vec![b'?'; k];
        // TODO: Find the shortest repeating instructions that match the known colors.
        for &(i, c) in &known_positions {
            // index pattern is i % k
            let instruction_index = i % k;
            if instructions[instruction_index] == b'?' {
                instructions[instruction_index] = c;
            } else if instructions[instruction_index] != c {
                continue 'candidate;
            }
        }
        return k;
    }
    0
}

fn main() {
    let input = fs::read_to_string("src/input.txt").expect("could not read input.txt");
    // let input =
    //    String::from("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");

    // let mut instruction_count = 0;
    let barcode: String = input.lines().collect();
    let instruction_count = fewest_instructions(barcode.as_bytes());

    // for line in input.lines().filter(|line| !line.is_empty()) {
    // barcode.len() is n
    // let barcode = line.as_bytes();
    // instruction_count += fewest_instructions(barcode);
    // }
    println!("Instructions needed are {}", instruction_count);
}

#[cfg(test)]
mod tests {
    use super::fewest_instructions;

    #[test]
    fn repeats_known_colors() {
        assert_eq!(fewest_instructions(b"rgbrgbrgbr"), 3);
    }

    #[test]
    fn finds_minimum_with_wildcard() {
        assert_eq!(fewest_instructions(b"?rv"), 2);
    }

    #[test]
    fn all_wildcards() {
        assert_eq!(fewest_instructions(b"???"), 1);
    }

    #[test]
    fn empty_barcode() {
        assert_eq!(fewest_instructions(b""), 0);
    }
}
