
use std::fs;
use std::collections::HashMap;

fn main() {

    let input = fs::read_to_string("src/input.txt").expect("failed to read");

    // Count occurences of each item
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let item: u64 = line.trim().parse().expect("not a number");
        *counts.entry(item).or_insert(0) += 1;
    }

    // Sort by count, high first
    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();
    let mut desc_sorted: Vec<(u64, u64)> = Vec::new();
    let mut asc_sorted: Vec<(u64, u64)> = Vec::new();

    // Stage 1 logic - top 3 highest so sort in descending
    desc_sorted = sorted.sort_by(|a, b| b.1.cmp(&a.1));

    // Stage 2 logic - bottom 3 so sort in ascending
    asc_sorted = sorted.sort_by(|a, b| a.1.cmp(&b.1));


    for (item, count) in &desc_sorted {
        println!("{item}: {count}");
    }

    // Mult top 3
    let answer_upper: u64 = desc_sorted.iter().take(3).map(|(id, _)| id).product();
    println!("Answer: {answer_upper}");

    // Mult bottom 3
    let answer_lower: u64 = asc_sorted.iter().take(3).map(|(id, _)| id).product();
    println!("Answer: {answer_lower}");
}
