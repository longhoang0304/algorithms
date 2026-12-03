use std::error::Error;
use std::io;

type Point = (isize, isize);

fn is_tree(grid: &[&[u8]], (r, c): Point) -> bool {
    let (Ok(r), Ok(c)) = (usize::try_from(r), usize::try_from(c)) else {
        return false;
    };
    grid.get(r).and_then(|row| row.get(c)) == Some(&b'#')
}

fn extract_trees(grid: &[&[u8]]) -> Vec<Point> {
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            (0..row.len())
                .filter(move |&c| row[c] == b'#')
                .map(move |c| (r as isize, c as isize))
        })
        .collect()
}

fn count_squares(grid: &[&[u8]]) -> usize {
    let trees = extract_trees(grid);
    let mut count = 0;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            // Row-major order already guarantees dr >= 0.
            let (dr, dc) = (r2 - r1, c2 - c1);
            if dc < 1 {
                continue;
            }
            // Rotate the edge 90° so it points downward: (dc, -dr).
            if is_tree(grid, (r2 + dc, c2 - dr)) && is_tree(grid, (r1 + dc, c1 - dr)) {
                count += 1;
            }
        }
    }
    count
}

fn solve(input: &str) -> usize {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect();

    count_squares(&grid)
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
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];
        for (map, want) in cases {
            assert_eq!(solve(map), want, "map:\n{map}");
        }
    }
}
