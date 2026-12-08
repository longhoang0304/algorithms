use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::io;

type Graph<'a> = HashMap<&'a str, HashSet<&'a str>>;
type Point = (i64, i64);

const ANCHORS: [(&str, Point); 3] = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
const TARGET: &str = "2026";

fn parse(line: &str) -> (&str, Vec<&str>) {
    let (start, end) = line.split_once('-').expect("line should contain '-'");
    (start, end.split(',').collect())
}

fn build_graph(input: &str) -> Graph<'_> {
    let mut lights = Graph::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (start, end) = parse(line);
        for other in end {
            lights.entry(start).or_default().insert(other);
            lights.entry(other).or_default().insert(start);
        }
    }
    lights
}

fn bfs<'a>(lights: &Graph<'a>, src: &'a str) -> HashMap<&'a str, i64> {
    let mut dist = HashMap::from([(src, 0)]);
    let mut queue = VecDeque::from([src]);
    while let Some(u) = queue.pop_front() {
        let d = dist[u];
        for &v in &lights[u] {
            if !dist.contains_key(v) {
                dist.insert(v, d + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}

fn grid_coords<'a>(lights: &Graph<'a>) -> HashMap<&'a str, Point> {
    let corners: Vec<&str> = lights
        .iter()
        .filter(|(_, e)| e.len() == 2)
        .map(|(&s, _)| s)
        .collect();
    assert_eq!(corners.len(), 4, "expected a square grid");

    let a = corners[0];
    let da = bfs(lights, a);
    let n = *da.values().max().unwrap() / 2;
    let b = *corners
        .iter()
        .find(|&&c| da[c] == n)
        .expect("a corner adjacent to the first one");
    let db = bfs(lights, b);

    lights
        .keys()
        .map(|&l| (l, ((da[l] + db[l] - n) / 2, (da[l] - db[l] + n) / 2)))
        .collect()
}

fn orient(p: Point, (swap, sx, sy): (bool, i64, i64)) -> Point {
    let (x, y) = if swap { (p.1, p.0) } else { p };
    (sx * x, sy * y)
}

fn solve(input: &str, anchors: &[(&str, Point); 3], target: &str) -> String {
    let lights = build_graph(input);
    let pos = grid_coords(&lights);

    let symmetries = [false, true]
        .into_iter()
        .flat_map(|swap| [(swap, 1, 1), (swap, 1, -1), (swap, -1, 1), (swap, -1, -1)]);

    let fits: Vec<_> = symmetries
        .filter_map(|sym| {
            let (first, (fx, fy)) = anchors[0];
            let (px, py) = orient(pos[first], sym);
            let shift = (fx - px, fy - py);
            anchors
                .iter()
                .all(|&(id, want)| {
                    let (x, y) = orient(pos[id], sym);
                    (x + shift.0, y + shift.1) == want
                })
                .then_some((sym, shift))
        })
        .collect();
    assert_eq!(fits.len(), 1, "anchors should fix exactly one orientation");

    let (sym, (dx, dy)) = fits[0];
    let (x, y) = orient(pos[target], sym);
    format!("{},{}", x + dx, y + dy)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input, &ANCHORS, TARGET));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn example() {
        let anchors = [("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))];
        assert_eq!(solve(EXAMPLE, &anchors, "7"), "12,22");
    }
}
