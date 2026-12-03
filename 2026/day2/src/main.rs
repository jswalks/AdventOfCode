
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

}
