use std::fs;

fn main() {
    let text = "roygbv";
    let waypoints: Vec<char> = text.chars().collect();

    let input = read_input();

    let mut position = 0;
    let mut step_count = 0;

    for &n in &input {
        loop {
            position = (position + 1) % waypoints.len();
            step_count += 1;

            if waypoints[position] == n {
                break;
            }
        }
    }

    println!("{}", step_count);
}

fn read_input() -> Vec<char> {
    let input = fs::read_to_string("input").expect("Make sure input file is presnt in Dir's root");

    let mut input: Vec<char> = input.chars().collect();
    input.pop().unwrap();

    input
}
