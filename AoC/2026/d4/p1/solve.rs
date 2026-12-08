use std::error::Error;
use std::io;

fn get_min_patt(barcode: &str) -> usize {
    let mut min_pattern = Vec<&u8>::new();
    let mut cur_pointer = -1;

    
}

fn solve(input: &str) -> usize {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();


    let mut result = 0;
    for line in lines {
        result += get_min_patt(line);
    }

    result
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
