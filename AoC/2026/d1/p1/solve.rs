use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::io;

fn solve(input: &str) -> Result<u64, Box<dyn Error>> {
    let mut counter: HashMap<u32, u32> = HashMap::new();
    for id in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        *counter.entry(id.parse()?).or_default() += 1;
    }

    let mut entries: Vec<(u32, u32)> = counter.into_iter().collect();
    entries.sort_unstable_by_key(|&(id, n)| (Reverse(n), id));

    Ok(entries
        .iter()
        .take(3)
        .map(|&(id, _)| u64::from(id))
        .product())
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE).unwrap(), 186276);
    }
}
