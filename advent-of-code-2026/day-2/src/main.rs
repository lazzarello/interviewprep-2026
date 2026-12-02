use std::fs;

fn main() {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut order = colors;
    order[1..].reverse();
    // let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    //
    let mut current_index = 0;
    let input = fs::read_to_string("src/input.txt").expect("could not read input.txt");
    // part-2 transformation
    let mut instructions: Vec<char> = input.trim().chars().collect();
    instructions.sort_by_key(|ch| {
        order
            .iter()
            .position(|color| color == ch)
            .expect("invalid instructions")
    });
    // let input = "vbgyor";
    let mut distance = 0;
    // part-1 loop
    // for ch in input.chars() {
    // part-2 loop
    for ch in instructions {
        for (target_index, &color) in colors.iter().enumerate() {
            if color == ch {
                // find target color index in colors
                // calculate forward distance from current color to target color
                if target_index > current_index {
                    // increment distance
                    distance += target_index - current_index;
                } else if target_index <= current_index {
                    // increment distance
                    distance += (colors.len() - current_index) + target_index;
                }
                // set current color
                current_index = target_index;
                // println!("{ch:?}");
            }
        }
    }
    println!("Traveled Distance is {distance}");
}
