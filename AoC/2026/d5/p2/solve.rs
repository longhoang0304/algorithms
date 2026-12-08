use std::collections::HashSet;
use std::error::Error;
use std::io;

#[derive(Debug)]
enum Op<'a> {
    Append(&'a str),
    Mul(u64),
    Div(u64),
    Replace(&'a str, &'a str),
    Oct,
    Bksp,
}

fn parse(token: &str) -> Result<Op<'_>, Box<dyn Error>> {
    let bad = || format!("bad button {token:?}");
    let s = token
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or_else(bad)?;
    let is_num = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());

    Ok(match s.as_bytes() {
        b"oct" => Op::Oct,
        b"bksp" => Op::Bksp,
        [b'*', ..] => Op::Mul(s[1..].parse()?),
        [b'/', ..] => match s[1..].parse::<u64>()? {
            0 => return Err(format!("division by zero in {token:?}").into()),
            a => Op::Div(a),
        },
        _ => match s.split_once("->") {
            Some((a, b)) if is_num(a) && is_num(b) => Op::Replace(a, b),
            None if is_num(s) => Op::Append(s),
            _ => return Err(bad().into()),
        },
    })
}

fn apply(v: u64, op: &Op) -> u64 {
    let digits = |s: String| -> u64 { s.parse().expect("screen only ever holds digits") };
    match op {
        Op::Append(a) if v == 0 => digits(a.to_string()),
        Op::Append(a) => digits(format!("{v}{a}")),
        Op::Mul(a) => v * a,
        Op::Div(a) => v / a,
        Op::Replace(a, b) => digits(v.to_string().replace(a, b)),
        Op::Bksp => v / 10,
        Op::Oct => digits(format!("{v:o}")),
    }
}

fn solve(input: &str) -> Result<u64, Box<dyn Error>> {
    let ops = input
        .split_whitespace()
        .map(parse)
        .collect::<Result<Vec<_>, _>>()?;

    // BFS by number of presses. `frontier` holds the values first reached at
    // the current depth; a value already seen at a shallower depth had more
    // presses left there, so expanding it again could not find anything new.
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    loop {
        frontier = frontier
            .iter()
            .flat_map(|&v| ops.iter().map(move |op| apply(v, op)))
            .filter(|&nv| nv.to_string().len() <= 4)
            .filter(|&nv| seen.insert(nv))
            .collect();

        if frontier.is_empty() || frontier.iter().all(|v| *v == 0) {
            break;
        }
    }

    Ok(seen.iter().sum())
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE).unwrap(), 35332647);
    }

    #[test]
    fn screen_caps_at_four_digits() {
        // 9 → 99 → 999 → 9999; the next [9] would show 99999, so it does nothing.
        assert_eq!(solve("[9]").unwrap(), 9 + 99 + 999 + 9999);
    }
}
