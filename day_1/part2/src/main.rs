use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = read_input();

    let mut numbers: HashMap<u32, u32> = HashMap::new();

    for num in input {
        *numbers.entry(num).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = numbers.iter().collect();

    sorted.sort_by_key(|value| value.1);

    let total = sorted[0].0 * sorted[1].0 * sorted[2].0;

    println!("total {}", total);

    Ok(())
}

fn read_input() -> Vec<u32> {
    let file =
        File::open("input").expect("Failed to open file, maybe input file is not in the root dir.");
    let reader = BufReader::new(file);
    let mut num_vec: Vec<u32> = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();

        let num: u32 = line.trim().parse().expect("Failed to parse!");
        num_vec.push(num);
    }

    num_vec
}
