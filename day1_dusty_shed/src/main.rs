use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let n: u64 = line.trim().parse().expect("NaN");
        *counts.entry(n).or_insert(0) += 1;
    }

    let (a, b, c) = top_three(&counts, true);
    let most_common = a * b * c;

    let (d, e, f) = top_three(&counts, false);
    let least_common = d * e * f;

    println!("most common IDs multiplied = {}", most_common);
    println!("least common IDs multiplied = {}", least_common);
}

fn top_three(counts: &HashMap<u64, u64>, ascending: bool) -> (u64, u64, u64) {
    let mut pairs: Vec<(u64, u64)> = counts.iter().map(|(&k, &v)| (k, v)).collect();
    pairs.sort_by(|a, b| {
        if ascending {
            a.1.cmp(&b.1)
        } else {
            b.1.cmp(&a.1)
        }
    });
    (pairs[0].0, pairs[1].0, pairs[2].0)
}
