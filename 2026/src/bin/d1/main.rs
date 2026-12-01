#![feature(binary_heap_into_iter_sorted)]
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

#[derive(Debug, Eq, PartialEq)]
struct Item {
    id: usize,
    freq: usize,
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.freq.partial_cmp(&other.freq)
    }
}

impl Ord for Item {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.freq.cmp(&other.freq)
    }
}

fn solve_p1(s: &str) -> usize {
    let mut nums = HashMap::new();

    for num in s.lines().map(|s| s.parse::<usize>().unwrap()) {
        nums.entry(num).and_modify(|f| *f += 1).or_insert(1);
    }

    let freqs: BinaryHeap<Item> = nums
        .into_iter()
        .map(|(v, f)| Item { id: v, freq: f })
        .collect();

    freqs.into_iter_sorted().take(3).map(|i| i.id).product()
}

fn solve_p2(s: &str) -> usize {
    let mut nums = HashMap::new();

    for num in s.lines().map(|s| s.parse::<usize>().unwrap()) {
        nums.entry(num).and_modify(|f| *f += 1).or_insert(1);
    }

    let freqs: BinaryHeap<Reverse<Item>> = nums
        .into_iter()
        .map(|(v, f)| Reverse(Item { id: v, freq: f }))
        .collect();

    freqs.into_iter_sorted().take(3).map(|i| i.0.id).product()
}

#[cfg(test)]
mod test {
    use crate::*;

    const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn sample_p1() {
        assert_eq!(solve_p1(SAMPLE), 186276)
    }

    #[test]
    fn sample_p2() {
        assert_eq!(solve_p2(SAMPLE), 193050)
    }
}
