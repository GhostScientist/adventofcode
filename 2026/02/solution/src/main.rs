use std::io;

const PATH: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let input = io::read_to_string(io::stdin().lock()).unwrap();
    let program = input.trim();

    println!("Part 1: {}", part_one(program));

    let (rearranged, distance) = part_two(program);
    println!("Part 2: {}", distance);
    if rearranged.len() <= 80 {
        println!("Rearranged: {}", rearranged);
    }
}

/// Index of a color in PATH (r=0, o=1, ... v=5).
fn color_index(c: char) -> usize {
    PATH.iter()
        .position(|&p| p == c)
        .unwrap_or_else(|| panic!("unexpected character in input: {:?}", c))
}

fn part_one(program: &str) -> usize {
    let mut position = 0; // start on 'r'
    let mut total = 0;
    for c in program.chars() {
        let target = color_index(c);
        let distance = (target + PATH.len() - position) % PATH.len();
        total += if distance == 0 { PATH.len() } else { distance };
        position = target;
    }
    total
}

fn part_two(program: &str) -> (String, usize) {
    // How many of each color we still have left to use.
    let mut remaining = [0usize; 6];
    for c in program.chars() {
        remaining[color_index(c)] += 1;
    }

    let mut position = 0; // start on 'r'
    let mut total = 0;
    let mut rearranged = String::with_capacity(program.len());

    for _ in 0..program.len() {
        // Try the furthest move first: 6 steps (same color), then 5, ... down to 1.
        for distance in (1..=PATH.len()).rev() {
            let candidate = (position + distance) % PATH.len();
            if remaining[candidate] > 0 {
                remaining[candidate] -= 1;
                total += distance;
                position = candidate;
                rearranged.push(PATH[candidate]);
                break;
            }
        }
    }
    (rearranged, total)
}