use std::collections::{HashSet, HashMap};
use std::error::Error;
use std::io;

fn parse(line: &str) -> (&str, Vec<&str>) {
    let (start, end) = line.split_once('-').expect("line should contain '-'");
    (start, end.split(",").collect())
}

fn solve(input: &str) -> usize {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    let mut lights: HashMap<&str, HashSet<&str>> = HashMap::new();
    for line in lines {
        let (start, end) = parse(line);
        // Wires aren't directional: record every connection on both lights.
        for other in end {
            lights.entry(start).or_default().insert(other);
            lights.entry(other).or_default().insert(start);
        }
    }

    // Peel the grid like an onion: each round removes the outer ring
    // (every light with fewer than 4 neighbors) until only the middle is left.
    while lights.len() > 1 {
        // 1. Read: pick the ring. Collecting plain `&str` keys ends the borrow
        //    of `lights`, so we're allowed to mutate it below.
        let ring: Vec<&str> = lights
            .iter()
            .filter(|(_, e)| e.len() < 4)
            .map(|(&s, _)| s)
            .collect();
        assert!(!ring.is_empty(), "no outer ring found: not a square grid?");

        // 2. Write: remove each ring light and unlink it from its neighbors.
        for start in ring {
            if let Some(end) = lights.remove(start) {
                for l in end {
                    if let Some(ns) = lights.get_mut(l) {
                        ns.remove(start);
                    }
                }
            }
        }
    }

    let middle = lights.keys().next().expect("grid should have an odd side length");
    middle.parse().expect("light IDs are numbers")
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), 6);
    }
}
