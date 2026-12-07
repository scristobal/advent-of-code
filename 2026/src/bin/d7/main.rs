use std::collections::{HashMap, HashSet};

fn main() {
    let s = include_str!("input.txt");

    let solution = solve_p1(s);
    println!("part 1: {},{}", solution.0, solution.1);
    let solution = solve_p2(s);
    println!("part 2: {},{}", solution.0, solution.1);
}

#[derive(Debug)]
enum Op {
    Location((isize, isize)),
    Relative(((isize, isize), usize)),
    Between((usize, usize)),
}

fn solve_p1<'input>(s: &'input str) -> (isize, isize) {
    let mut names = HashMap::new();

    let mut get_name = |s: &'input str| -> usize {
        let s = s.trim();
        let Some(&id) = names.get(s) else {
            let size = names.len();
            names.insert(s, size);
            return size;
        };
        return id;
    };

    let mut ops = Vec::new();

    for line in s.lines() {
        let (node, ins) = line.split_once(" is ").unwrap();
        let node = get_name(node);

        let op = match &ins[..2] {
            "at" => {
                let (x, y) = ins[3..].split_once(",").unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());

                Op::Location((x, y))
            }
            "be" => {
                let (orig, dest) = ins[8..].split_once(" and ").unwrap();
                let (orig, dest) = (get_name(orig), get_name(dest));

                Op::Between((orig, dest))
            }
            _ => {
                let (delta, base) = ins.split_once(" from ").unwrap();
                let (x, y) = delta.split_once(",").unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                let base = get_name(base);

                Op::Relative(((x, y), base))
            }
        };

        ops.push((node, op, false));
    }

    let target = get_name(&"SHOVEL");
    let mut locs = HashMap::new();

    while ops.iter().any(|(_, _, res)| *res == false) {
        for i in 0..ops.len() {
            let (node, op, res) = &mut ops[i];

            if *res == true {
                continue;
            }

            match *op {
                Op::Location(loc) => {
                    locs.insert(*node, loc);
                    *res = true;
                }
                Op::Relative((delta, base)) => {
                    if let Some(base) = locs.get(&base) {
                        locs.insert(*node, (base.0 + delta.0, base.1 + delta.1));
                        *res = true;
                    }
                }
                Op::Between((orig, dest)) => {
                    if let Some(orig) = locs.get(&orig)
                        && let Some(dest) = locs.get(&dest)
                    {
                        locs.insert(*node, ((orig.0 + dest.0) / 2, (orig.1 + dest.1) / 2));
                        *res = true;
                    }
                }
            }

            if let Some(loc) = locs.get(&target) {
                return *loc;
            }
        }
    }

    locs[&target]
}

fn gcd(a: isize, b: isize) -> isize {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn solve_p2<'input>(s: &'input str) -> (isize, isize) {
    let names: HashMap<&str, usize> = s
        .split_whitespace()
        .filter(|w| w.chars().all(|c| c.is_ascii_uppercase()))
        .collect::<HashSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(id, name)| (name, id))
        .collect();

    let n = names.len();

    let mut m = Vec::new();

    for line in s.lines() {
        let (node, ins) = line.split_once(" is ").unwrap();
        let node = names[node];

        let mut row = vec![0; n + 2];

        match &ins[..2] {
            "at" => {
                let (x, y) = ins[3..].split_once(",").unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());

                row[node] += 1;
                (row[n], row[n + 1]) = (x, y);
            }
            "be" => {
                let (orig, dest) = ins[8..].split_once(" and ").unwrap();
                let (orig, dest) = (names[orig], names[dest]);

                row[node] += 2;
                row[orig] -= 1;
                row[dest] -= 1;
            }
            _ => {
                let (delta, base) = ins.split_once(" from ").unwrap();
                let (x, y) = delta.split_once(",").unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                let base = names[base];

                row[node] += 1;
                row[base] -= 1;
                (row[n], row[n + 1]) = (x, y);
            }
        };

        m.push(row);
    }

    let mut next_pivot_row = 0;

    for pivot_col in 0..n {
        let Some(non_empty_row) = (next_pivot_row..m.len()).find(|&i| m[i][pivot_col] != 0) else {
            continue;
        };
        m.swap(next_pivot_row, non_empty_row);

        for row in 0..m.len() {
            if row == next_pivot_row || m[row][pivot_col] == 0 {
                continue;
            }

            let (a, b) = (m[row][pivot_col], m[next_pivot_row][pivot_col]);
            for col in 0..n + 2 {
                m[row][col] = b * m[row][col] - a * m[next_pivot_row][col];
            }

            let common_factor = m[row].iter().fold(0, |g, &v| gcd(g, v));
            if common_factor > 1 {
                for v in m[row].iter_mut() {
                    *v /= common_factor;
                }
            }
        }

        next_pivot_row += 1;
    }

    let target = names[&"X"];

    let row = m
        .iter()
        .find(|row| row[target] != 0 && (0..n).all(|k| k == target || row[k] == 0))
        .unwrap();

    (row[n] / row[target], row[n + 1] / row[target])
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn sample_p1() {
        let sample = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let solution = solve_p1(sample);
        assert_eq!(solution, (10185, 13797))
    }
}
