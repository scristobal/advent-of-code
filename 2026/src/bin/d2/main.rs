use std::collections::HashSet;

fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

//    r  o  y  g  b  v
// r [0, 1, 2, 3, 4, 5]
// o [5, 0, 1, 2, 3, 4]
// y [4, 5, 0, 1, 2, 3]
// g [3, 4, 5, 0, 1, 2]
// b [2, 3, 4, 5, 0, 1]
// v [1, 2, 3, 4, 5, 0]
fn dist(a: usize, b: usize) -> usize {
    if b > a {
        return b - a;
    } else {
        return 6 - (a - b);
    }
}

fn value(c: &char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn solve_p1(s: &str) -> usize {
    let mut total_dist = 0;
    let mut curr = 0;

    for char in s.chars() {
        let Some(next) = value(&char) else {
            return total_dist;
        };
        total_dist += dist(curr, next);
        curr = next;
    }

    total_dist
}

fn solve_p2(s: &str) -> usize {
    let mut seen = HashSet::with_capacity(6);

    let mut total_dist = 0;

    for char in s.chars() {
        let Some(next) = value(&char) else {
            continue;
        };

        if seen.contains(&next) {
            total_dist += 6;
        } else {
            seen.insert(next);
        }
    }

    let mut curr = 0;

    while !seen.is_empty() {
        let mut max_dist = 0;
        let mut max_next = 0;

        for next in &seen {
            if dist(curr, *next) > max_dist {
                max_dist = dist(curr, *next);
                max_next = *next;
            }
        }

        total_dist += max_dist;
        curr = max_next;
        seen.remove(&max_next);
    }

    total_dist
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn sample_p1() {
        assert_eq!(solve_p1("obbvb"), 16);
        assert_eq!(solve_p1("roygbv"), 11);
        assert_eq!(solve_p1("vbgyor"), 30);
        assert_eq!(solve_p1("vvvvvv"), 35);
    }

    #[test]
    fn sample_p2() {
        assert_eq!(solve_p2("rybryb"), 32);
        assert_eq!(solve_p2("vrvbvg"), 33);
        assert_eq!(solve_p2("groovyyoyo"), 55);
        assert_eq!(solve_p2("roygbvroygbvroygbv"), 103);
    }
}
