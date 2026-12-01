use std::io::{self, BufRead};

/*
 * Complete the 'maximizeNonOverlappingMeetings' function below.
 *
 * The function is expected to return an INTEGER.
 * The function accepts 2D_INTEGER_ARRAY meetings as parameter.
 */

fn maximizeNonOverlappingMeetings(meetings: &[Vec<i32>]) -> i32 {
    let mut count = 0;
    let mut last_end = 0;
    let mut sorted = meetings.to_vec();
    sorted.sort_by_key(|meeting| meeting[1]);
    for meeting in sorted {
        if meeting[0] >= last_end {
            count += 1;
            last_end = meeting[1];
        } else if meeting[0] < last_end {
            continue;
        }
    }
    count
}

fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let meetings_rows = stdin_iterator
        .next()
        .unwrap()
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();
    let meetings_columns = stdin_iterator
        .next()
        .unwrap()
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();

    let mut meetings: Vec<Vec<i32>> = Vec::with_capacity(meetings_rows as usize);

    for i in 0..meetings_rows as usize {
        meetings.push(Vec::with_capacity(meetings_columns as usize));

        meetings[i] = stdin_iterator
            .next()
            .unwrap()
            .unwrap()
            .trim_end()
            .split(' ')
            .map(|s| s.to_string().parse::<i32>().unwrap())
            .collect();
    }

    let result = maximizeNonOverlappingMeetings(&meetings);

    println!("{}", result);
}
