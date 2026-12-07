use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));

    let solution = solve_p2(s);
    println!("part 2: {},{}", solution.0, solution.1);
}

fn solve_p1(s: &str) -> usize {
    let mut pairs = Vec::new();
    let mut inside = HashSet::new();

    for line in s.lines() {
        let (a, bs) = line.split_once("-").unwrap();

        let a = a.parse().unwrap();
        inside.insert(a);

        for b in bs.split(",") {
            let b = b.parse().unwrap();
            pairs.push((a, b));
            inside.insert(b);
        }
    }

    while inside.len() > 1 {
        let mut counts = HashMap::new();

        for pair in &pairs {
            if inside.contains(&pair.0) && inside.contains(&pair.1) {
                counts.entry(pair.0).and_modify(|c| *c += 1).or_insert(1);
                counts.entry(pair.1).and_modify(|c| *c += 1).or_insert(1);
            }
        }

        for (a, _) in counts.iter().filter(|&(_, &c)| c != 4) {
            inside.remove(a);
        }
    }

    *inside.iter().next().unwrap()
}

fn dist_map(adj: &HashMap<usize, HashSet<usize>>) -> HashMap<(usize, usize), isize> {
    let mut dist = HashMap::new();

    for &a in adj.keys() {
        dist.insert((a, a), 0);
        let mut queue = VecDeque::from([a]);

        while let Some(b) = queue.pop_front() {
            let d = dist[&(a, b)] + 1;

            for &c in &adj[&b] {
                if !dist.contains_key(&(a, c)) {
                    dist.insert((a, c), d);
                    queue.push_back(c);
                }
            }
        }
    }

    dist
}

fn at_dist(&(x, y): &(isize, isize), d: isize) -> Vec<(isize, isize)> {
    let mut res = Vec::new();

    for dx in 0..=d {
        let dy = d - dx;

        for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            res.push((x + sx * dx, y + sy * dy));
        }
    }

    res
}

fn solve_p2(s: &str) -> (isize, isize) {
    let mut adj = HashMap::<usize, HashSet<usize>>::new();

    for line in s.lines() {
        let (a, bs) = line.split_once("-").unwrap();

        let a = a.parse().unwrap();

        for b in bs.split(",").map(|b| b.parse().unwrap()) {
            adj.entry(a).or_default().insert(b);
            adj.entry(b).or_default().insert(a);
        }
    }

    let dist = dist_map(&adj);

    let mut coords = HashMap::new();

    coords.insert(1, (47, 30));
    coords.insert(2, (29, 59));
    coords.insert(3, (56, 35));

    while coords.len() < adj.len() {
        'outer: for i in adj.keys() {
            if coords.contains_key(i) {
                continue;
            }

            let mut candidates = at_dist(&coords[&1], dist[&(*i, 1)]);

            for j in 2..adj.len() {
                let Some(j_coord) = coords.get(&j) else {
                    continue;
                };

                candidates.retain(|c| at_dist(&j_coord, dist[&(*i, j)]).contains(c));

                if candidates.len() == 1 {
                    coords.insert(*i, candidates[0]);
                    if *i == 2026 {
                        return candidates[0];
                    }
                    continue 'outer;
                }
            }
        }
    }

    unreachable!()
}
