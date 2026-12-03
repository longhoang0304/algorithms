use std::error::Error;
use std::io;

const DIAL: i32 = 100;
const START: i32 = 50;

fn parse(line: &str) -> Result<i32, Box<dyn Error>> {
    let (dir, n) = line.split_at(1);
    let n: i32 = n.parse()?;
    match dir {
        "L" => Ok(-n),
        "R" => Ok(n),
        _ => Err(format!("bad rotation {line:?}").into()),
    }
}

fn zeros_passed(pos: i32, delta: i32) -> i32 {
    let start = if delta >= 0 { pos } else { (DIAL - pos) % DIAL };
    (start + delta.abs()) / DIAL
}

fn solve(input: &str) -> Result<i32, Box<dyn Error>> {
    let deltas = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(parse)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(deltas
        .into_iter()
        .scan(START, |pos, d| {
            let zeros = zeros_passed(*pos, d);
            *pos = (*pos + d).rem_euclid(DIAL);
            Some(zeros)
        })
        .sum())
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE).unwrap(), 6);
    }

    #[test]
    fn full_turns() {
        assert_eq!(solve("R1000").unwrap(), 10);
        assert_eq!(solve("L1000").unwrap(), 10);
    }

    #[test]
    fn edges() {
        assert_eq!(zeros_passed(0, -100), 1); // full left turn from 0
        assert_eq!(zeros_passed(0, -5), 0); // leaving 0 doesn't count
        assert_eq!(zeros_passed(5, -5), 1); // landing on 0 counts
        assert_eq!(zeros_passed(99, 1), 1);
    }
}
