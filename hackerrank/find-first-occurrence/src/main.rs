use std::io::{self, BufRead};

/*
 * Complete the 'findFirstOccurrence' function below.
 *
 * The function is expected to return an INTEGER.
 * The function accepts following parameters:
 *  1. INTEGER_ARRAY nums
 *  2. INTEGER target
 */

fn findFirstOccurrence(nums: &[i32], target: i32) -> i32 {
    let mut best: i32 = -1;
    if !nums.is_empty() {
        let mut low = 0;
        let mut high = nums.len() - 1;
        while low <= high {
            let mid = (low + high) / 2;
            if nums[mid] == target {
                best = mid as i32;
                if mid == 0 {
                    break;
                }
                // keep looking left for an earlier match
                high = mid - 1;
            }
            if nums[mid] < target {
                // The midpoint and everything to its left are too small
                low = mid + 1;
            }
            if nums[mid] > target {
                if mid == 0 {
                    return -1;
                };
                high = mid - 1;
            }
        }
    }
    // best is still  -1 because no match was recorded
    best
}

fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let nums_count = stdin_iterator
        .next()
        .unwrap()
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();

    let mut nums: Vec<i32> = Vec::with_capacity(nums_count as usize);

    for _ in 0..nums_count {
        let nums_item = stdin_iterator
            .next()
            .unwrap()
            .unwrap()
            .trim()
            .parse::<i32>()
            .unwrap();
        nums.push(nums_item);
    }

    let target = stdin_iterator
        .next()
        .unwrap()
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();

    let result = findFirstOccurrence(&nums, target);

    println!("{}", result);
}
