
use std::fs;


fn distance(a: i32, b: i32) -> i32 {

    let diff: i32 = (b - a).rem_euclid(6);

    diff
}

fn main() {

    let input = fs::read_to_string("src/input.txt").expect("failed to read");

    let pattern = vec!["r", "o", "y", "g", "b", "v"].into_iter().enumerate();

    let count:i32 = 0

    for (i, item) in pattern {
        println!("{i}: {item}");
    }

    for i in input.len() {
       count += distance(input.i, input.(i+1)) 
    }

    print("Answer for part 1: {count}")

}
