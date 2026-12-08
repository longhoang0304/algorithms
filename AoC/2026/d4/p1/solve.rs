use std::error::Error;
use std::io;

fn fits(code: &[u8], p: usize) -> bool {
    let mut slots = vec![b'?'; p];
    code.iter().enumerate().all(|(i, &c)| {
        if c == b'?' {
            return true;
        }
        let slot = &mut slots[i % p];
        if *slot == b'?' {
            *slot = c;
        }
        *slot == c
    })
}

fn min_pattern(barcode: &str) -> usize {
    let code = barcode.as_bytes();
    (1..=code.len())
        .find(|&p| fits(code, p))
        .expect("p = len always fits a non-empty barcode")
}

fn solve(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(min_pattern)
        .sum()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), 16);
    }

    #[test]
    fn each_barcode() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (code, want) in cases {
            assert_eq!(min_pattern(code), want, "barcode {code}");
        }
    }
}
