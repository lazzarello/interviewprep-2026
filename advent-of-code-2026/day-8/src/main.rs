fn main() {
    // let mut letters: Vec<u8> = Vec::new();
    // example data
    // let seed = "abcde";
    // part 1 was easy, only 60
    // part 2 adds one hundred trillion
    // let password_start: u64 = 60 + 100000000000000;
    // let password_length = 8;
    let seed = "qkbfmvhp";
    let password_start = 1453 + 100000000000000;
    let password_length = 16;
    // neat, extend the vector to contain all characters of example seed as clones
    // letters.extend_from_slice(seed.as_bytes());

    // this loops one hundred trillion (and change) times
    // let required_length = password_start + password_length - 1;
    // test position before using the hundred trillion spaces
    // some positions need many jumps
    let seed_length = seed.len() as u64;
    let mut password = String::new();
    for position in password_start..password_start + password_length {
        let mut target_position = position;

        while target_position > seed_length {
            let mut current_step: u64 = 1;
            let mut simulated_length = seed_length;
            // Replace copying/appending with a numeric length counter
            // let mut new_letters = letters[start..start + current_step].to_vec();
            // new_letters.reverse();
            // letters.extend_from_slice(&new_letters);
            while simulated_length < target_position {
                simulated_length += current_step;
                current_step += 1;
            }
            // the step that created our target
            let completed_step = current_step - 1;
            // how many letters existed before completed_step
            let previous_length = simulated_length - completed_step;
            // where completed_step letters begin
            let block_start = previous_length + 1;
            let source_last = 2 * completed_step - 1;
            let offset = target_position - block_start;
            let previous_position = source_last - offset;
            println!("Position {target_position} copied position {previous_position}");
            target_position = previous_position;
        }
        let index = (target_position - 1) as usize;
        password.push(char::from(seed.as_bytes()[index]));
    }
    println!("Password: {password}")
    // now target is a one-based position inside seed, which is much shorter than the required length
    // let letter = char::from(seed.as_bytes()[target_position - 1]);
    // println!("Letter: {letter}");
    // println!("Found password at iteration {current_step}");
    // let start = password_start - 1;
    // let password = &letters[start..start + password_length];
    // println!("{}", std::str::from_utf8(password).unwrap());
}
