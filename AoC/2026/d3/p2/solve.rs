use std::error::Error;
use std::io;

fn solve(input: &str) -> usize {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect();

    let mut count = 0;
    for (r, row) in grid.iter().enumerate() {
        let trees: Vec<usize> = (0..row.len()).filter(|&c| row[c] == b'#').collect();
        for (i, &c1) in trees.iter().enumerate() {
            for &c2 in &trees[i + 1..] {
                let k = c2 - c1;
                // k only grows as c2 moves right, so once the bottom row is off
                // the grid, every later pair is too.
                let Some(bottom) = grid.get(r + k) else {
                    break;
                };
                if bottom[c1] == b'#' && bottom[c2] == b'#' {
                    count += 1;
                }
            }
        }
    }
    count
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
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];
        for (map, want) in cases {
            assert_eq!(solve(map), want, "map:\n{map}");
        }
    }
}
