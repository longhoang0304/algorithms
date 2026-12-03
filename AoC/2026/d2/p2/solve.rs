use std::error::Error;
use std::io;

const COLORS: &str = "roygbv";

fn color(c: char) -> Result<usize, Box<dyn Error>> {
    COLORS
        .find(c)
        .ok_or_else(|| format!("unknown color {c:?}").into())
}

fn dist(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

fn solve(input: &str) -> Result<usize, Box<dyn Error>> {
    let mut counts = [0usize; 6];
    for c in input.trim().chars() {
        counts[color(c)?] += 1;
    }

    let mut pos = 0; // start at red
    let mut total = 0;
    for next in (0..6).map(|i| (6 - i) % 6) {
        let n = counts[next];
        if n == 0 {
            continue;
        }
        // First move onto this color, then (n - 1) full laps of 6.
        total += dist(pos, next) + (n - 1) * 6;
        pos = next;
    }
    Ok(total)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        for (program, want) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(solve(program).unwrap(), want, "program {program}");
        }
    }
}
