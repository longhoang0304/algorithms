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

fn min_pattern(code: &[u8]) -> usize {
    (1..=code.len())
        .find(|&p| fits(code, p))
        .expect("p = len always fits a non-empty barcode")
}

fn solve(input: &str) -> usize {
    let code: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_pattern(&code)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), 16);
    }

    #[test]
    fn newlines_are_ignored() {
        assert_eq!(solve("rgb\nrgb\r\nr"), 3);
    }
}
