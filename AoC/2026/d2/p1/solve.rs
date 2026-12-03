use std::error::Error;
use std::io;

/// Waypoint colors in the order they repeat along the path.
const COLORS: &str = "roygbv";

/// 0-based index of a color in `COLORS`.
fn color(c: char) -> Result<usize, Box<dyn Error>> {
    COLORS
        .find(c)
        .ok_or_else(|| format!("unknown color {c:?}").into())
}

/// Clicks from waypoint `from` to the next waypoint of color `to` (1..=6).
fn dist(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

fn solve(input: &str) -> Result<usize, Box<dyn Error>> {
    let mut pos = 0; // start at red
    let mut total = 0;
    for c in input.trim().chars() {
        let next = color(c)?;
        total += dist(pos, next);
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
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(solve(program).unwrap(), want, "program {program}");
        }
    }
}
