use std::collections::HashMap;
use std::error::Error;
use std::io;

type Point = (i64, i64);

#[derive(Debug)]
enum Rule<'a> {
    At(Point),
    Offset(Point, &'a str),
    Between(&'a str, &'a str),
}

fn parse_point(s: &str) -> Result<Point, Box<dyn Error>> {
    let (x, y) = s.split_once(',').ok_or_else(|| format!("bad point {s:?}"))?;
    Ok((x.parse()?, y.parse()?))
}

fn parse_line(line: &str) -> Result<(&str, Rule<'_>), Box<dyn Error>> {
    let bad = || format!("bad line {line:?}");
    let (name, rest) = line.split_once(" is ").ok_or_else(bad)?;

    let rule = if let Some(p) = rest.strip_prefix("at ") {
        Rule::At(parse_point(p)?)
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").ok_or_else(bad)?;
        Rule::Between(a, b)
    } else if let Some((delta, from)) = rest.split_once(" from ") {
        Rule::Offset(parse_point(delta)?, from)
    } else {
        return Err(bad().into());
    };

    Ok((name, rule))
}

fn parse(input: &str) -> Result<HashMap<&str, Vec<Rule<'_>>>, Box<dyn Error>> {
    let mut rules: HashMap<&str, Vec<Rule>> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rule) = parse_line(line)?;
        rules.entry(name).or_default().push(rule);
    }
    Ok(rules)
}

fn locate(rule: &Rule, known: &HashMap<&str, Point>) -> Option<Point> {
    match *rule {
        Rule::At(p) => Some(p),
        Rule::Offset((dx, dy), from) => {
            let &(x, y) = known.get(from)?;
            Some((x + dx, y + dy))
        }
        Rule::Between(a, b) => {
            let &(ax, ay) = known.get(a)?;
            let &(bx, by) = known.get(b)?;
            Some(((ax + bx) / 2, (ay + by) / 2))
        }
    }
}

fn resolve<'a>(rules: &HashMap<&'a str, Vec<Rule<'a>>>) -> HashMap<&'a str, Point> {
    let mut known: HashMap<&str, Point> = HashMap::new();
    loop {
        let found: Vec<(&str, Point)> = rules
            .iter()
            .filter(|(name, _)| !known.contains_key(*name))
            .filter_map(|(&name, routes)| {
                routes
                    .iter()
                    .find_map(|r| locate(r, &known))
                    .map(|p| (name, p))
            })
            .collect();
        if found.is_empty() {
            return known;
        }
        known.extend(found);
    }
}

fn solve(input: &str) -> Result<String, Box<dyn Error>> {
    let rules = parse(input)?;
    let known = resolve(&rules);
    let (x, y) = known.get("SHOVEL").ok_or("SHOVEL can't be located")?;
    Ok(format!("{x},{y}"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    println!("{}", solve(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE).unwrap(), "10185,13797");
    }
}
