
// Stage 1

use std::fs;
use std::collections::HashMap;

fn main() {

    let input = fs::read_to_string("src/input.txt").expect("failed to read");

    // Count occurences of each item
    let mut counts: HashMap<&str, u64> = HashMap::new();
    for line in input.lines() {
        let item = line.trim();
        *counts.entry(item).or_insert(0) += 1;
    }

    // Sort by count, high first
    let mut sorted: Vec<(&str, u64)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    for (item, count) in &sorted {
        println!("{item}: {count}");
    }

    // Mult top 3
    let answer: u64 = sorted.iter().take(3).map(|(_, c)| c).product();
    println!("Answer: {answer}");
}
