use std::error::Error;
use std::io;

fn solve(input: &str) -> usize {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    // TODO
    lines.len()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let cases: [(&str, usize); 0] = [
            // ("example input", expected),
        ];
        for (input, want) in cases {
            assert_eq!(solve(input), want, "input:\n{input}");
        }
    }
}
