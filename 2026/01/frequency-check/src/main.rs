use std::io::{self, BufRead};

fn main() {
    let numbers: Vec<i32> = io::stdin()
        .lock()
        .lines()
        .filter_map(|line| line.ok())
        .filter_map(|line| line.trim().parse().ok())
        .collect();

    let mut counts = std::collections::HashMap::new();
    for &n in &numbers {
        *counts.entry(n).or_insert(0) += 1;
    }
    
    let mut by_freq: Vec<(i32, usize)> = counts.into_iter().collect();

    // I'm not gonna separate the part 1 and part 2 since the change is small.
    // To get the three most frequent integers, compare a and b.
    // To get the three least frequent integers, compare b and a.
    
    by_freq.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let product = by_freq[0].0 * by_freq[1].0 * by_freq[2].0;
    println!("Product of three most common integers: {}", product);
}

