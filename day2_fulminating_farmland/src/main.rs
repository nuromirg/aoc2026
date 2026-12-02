use std::{collections::HashMap, fs};

fn main() {
    // Sequence is red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)

    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let colors = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut counts = [0u32; 6];

    let mut cycles: u32 = 0;
    let mut current: u32 = 0;

    for ch in input.trim().chars() {
        counts[colors[&ch] as usize] += 1;
        let next = colors.get(&ch).unwrap();
        if *next <= current {
            cycles += 1;
        }

        current = *next
    }

    let mut rearranged_cycles = counts[0];
    let mut rearranged_current: u32 = 0;
    for i in (1..counts.len()).rev() {
        if counts[i] == 0 {
            continue;
        }
        let rearranged_next = i as u32;
        if rearranged_next <= rearranged_current {
            rearranged_cycles += 1;
        }

        rearranged_cycles += counts[i] - 1; // each remaining occurance of the same color adds a full cycle (counted the red step)
        rearranged_current = rearranged_next;
    }

    println!("distance={}", cycles * colors.len() as u32 + current);
    println!(
        "rearranged distance={}",
        rearranged_cycles * colors.len() as u32 + rearranged_current
    )
}
