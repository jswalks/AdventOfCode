
use std::fs;
use stf::collections::HashMap


fn distance(a: i32, b: i32) -> i32 {

    let diff: i32 = (b - a).rem_euclid(6);

    diff
}

fn main() {

    let input = fs::read_to_string("src/input.txt").expect("failed to read");

    let pattern: HashMap<char, i32> = ['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .enumerate()
        .map(|(i, c)| (c, i as i32))

    let numbers: Vec<i32> = input.triim().chars().map(|c| pattern[&c]).collect();


    println!("{:?}", numbers);


    for i in 0..letters.len() {
        j = i + 1
        count += distance(input.i, input.j)) 
    }

    println!("Answer for part 1: {count}")

}
