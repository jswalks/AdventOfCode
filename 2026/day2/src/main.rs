
use std::fs;
use std::collections::HashMap;


fn distance(a: i32, b: i32) -> i32 {

    let mut diff: i32 = (b - a).rem_euclid(6);

    if diff == 0 {
        diff = 6
    }

    diff
}

fn main() {

    let input = fs::read_to_string("src/input.txt").expect("failed to read");

    let pattern: HashMap<char, i32> = ['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .enumerate()
        .map(|(i, c)| (c, i as i32))
        .collect();

    let mut numbers: Vec<i32> = input.trim().chars().map(|c| pattern[&c]).collect();
    numbers.insert(0,0);

    println!("{:?}", numbers);

    let mut count: i32 = 0;

    for i in 0..(numbers.len() - 1) {
        let j = i + 1;
        count += distance(numbers[i], numbers[j])
    };

    println!("Answer for part 1: {count}");

    // part 2

    let mut counts: HashMap<char, i32> = HashMap::new();

    for c in input.trim().chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // How many instructions of each colour are left, indexed by colour number (r=0 ... v=5)
    let mut remaining = [0i32; 6];
    for (c, n) in &counts {
        remaining[pattern[c] as usize] = *n;
    }

    let mut position: i32 = 0; // start on red
    let mut total: i64 = 0;

    // Keep going until every instruction is used
    while remaining.iter().any(|&n| n > 0) {
        // Greedy: pick the colour still available that moves the robot furthest
        let next = (0..6)
            .filter(|&c| remaining[c as usize] > 0)
            .max_by_key(|&c| distance(position, c))
            .unwrap();

        total += distance(position, next) as i64;
        remaining[next as usize] -= 1;
        position = next;
    }

    println!("{:?}", counts);
    println!("Answer for part 2: {total}");
}
