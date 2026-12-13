use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

fn new_map(s: &str) -> (Vec<HashSet<(usize, usize)>>, usize) {
    let size = s.lines().count() - 2;
    let num_blocks = s.chars().filter(|c| *c == '@').count();

    let mut maps = vec![];

    for i in 0..num_blocks {
        let mut paths = HashSet::new();

        let mut y = 0;
        for line in s.lines() {
            let mut x = 0;
            for char in line.chars() {
                match char {
                    '@' | 'S' | '.' => {
                        if x / (size + 1) == i {
                            paths.insert((x % (size + 1), y));
                        }
                    }
                    _ => {}
                }
                x += 1;
            }
            y += 1;
        }
        maps.push(paths);
    }

    (maps, size)
}

fn solve_p1(s: &str) -> usize {
    let mut res = 1;

    for block in s.split("\n\n") {
        let (maps, size) = new_map(block);
        res *= maps
            .into_iter()
            .map(|map| solve_map(map, size))
            .sum::<usize>();
    }
    res
}

fn solve_map(map: HashSet<(usize, usize)>, size: usize) -> usize {
    let mut dist = HashMap::from([((1, 1), 0)]);
    let mut queue = VecDeque::from([(1, 1)]);

    while let Some((x, y)) = queue.pop_front() {
        let d = dist[&(x, y)];

        if (x, y) == (size, size) {
            return d;
        }

        for q in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if map.contains(&q) && !dist.contains_key(&q) {
                dist.insert(q, d + 1);
                queue.push_back(q);
            }
        }
    }

    unreachable!()
}

fn solve_p2(s: &str) -> usize {
    let mut res = 1;

    for block in s.split("\n\n") {
        let (paths, size) = new_map(block);
        res *= solve_maps_sync(paths, size);
    }

    res
}

fn dists_from(
    start: (usize, usize),
    map: &HashSet<(usize, usize)>,
) -> HashMap<(usize, usize), usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some((x, y)) = queue.pop_front() {
        let d = dist[&(x, y)];
        for q in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if map.contains(&q) && !dist.contains_key(&q) {
                dist.insert(q, d + 1);
                queue.push_back(q);
            }
        }
    }
    dist
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct State {
    score: Reverse<usize>,
    dist: usize,
    points: Vec<(usize, usize)>,
}

fn solve_maps_sync(maps: Vec<HashSet<(usize, usize)>>, size: usize) -> usize {
    let n = maps.len();

    let mut dist = HashMap::new();
    let mut open = BinaryHeap::new();

    let end = (size, size);
    let to_end: Vec<_> = maps.iter().map(|m| dists_from(end, m)).collect();

    open.push(State {
        score: Reverse(to_end.iter().map(|p| p[&(1, 1)]).max().unwrap()),
        dist: 0,
        points: vec![(1, 1); n],
    });

    dist.insert(vec![(1, 1); n], 0);

    while let Some(State {
        dist: d, points, ..
    }) = open.pop()
    {
        if points.iter().all(|&p| p == end) {
            return d;
        }

        if let Some(best_dist) = dist.get(&points)
            && *best_dist < d
        {
            continue;
        }

        let push_by = |dx: isize, dy: isize| -> Vec<(usize, usize)> {
            points
                .iter()
                .cloned()
                .enumerate()
                .map(|(i, (x, y))| {
                    let nx = x.wrapping_add_signed(dx);
                    let ny = y.wrapping_add_signed(dy);
                    if maps[i].contains(&(nx, ny)) {
                        (nx, ny)
                    } else {
                        (x, y)
                    }
                })
                .collect()
        };

        for q in [push_by(1, 0), push_by(-1, 0), push_by(0, -1), push_by(0, 1)] {
            let is_shorter = dist.get(&q).map_or(true, |best_dist| (d + 1) < *best_dist);

            if is_shorter {
                let score = d
                    + 1
                    + to_end
                        .iter()
                        .enumerate()
                        .map(|(i, p)| p[&q[i]])
                        .max()
                        .unwrap();

                open.push(State {
                    score: Reverse(score),
                    dist: d + 1,
                    points: q.clone(),
                });
                dist.insert(q, d + 1);
            }
        }
    }

    unreachable!()
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn sample_p1() {
        let sample = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let solution = solve_p1(sample);
        assert_eq!(solution, 48384)
    }

    #[test]
    fn sample_p2() {
        let sample = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let solution = solve_p2(sample);
        assert_eq!(solution, 21 * 16 * 34)
    }
}
