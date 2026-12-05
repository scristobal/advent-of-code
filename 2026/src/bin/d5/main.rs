use std::collections::HashSet;

fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

//  0    1      2     3    4   5    6      7      8
// [5] [*6] [1->9] [oct] [/3] [3] [*7] [bksp] [0->9]
fn apply(op: usize, acc: usize) -> usize {
    match op {
        0 => acc * 10 + 5,
        1 => acc * 6,
        2 => acc.to_string().replace("1", "9").parse().unwrap(),
        3 => format!("{acc:o}").parse().unwrap(),
        4 => acc / 3,
        5 => acc * 10 + 3,
        6 => acc * 7,
        7 => acc / 10,
        8 => acc.to_string().replace("0", "9").parse().unwrap(),
        _ => unreachable!(),
    }
}

fn solve_p1(_s: &str) -> usize {
    let mut reachable = HashSet::new();

    for i in 0..=8 {
        for j in 0..=8 {
            for k in 0..=8 {
                let mut num = 0;
                num = apply(i, num);
                num = apply(j, num);
                num = apply(k, num);

                reachable.insert(num);
            }
        }
    }

    reachable.iter().sum()
}

fn solve_p2(_s: &str) -> usize {
    let mut reachable = HashSet::new();
    let mut stack = Vec::new();

    stack.push(0);

    while let Some(num) = stack.pop() {
        if reachable.contains(&num) {
            continue;
        }

        for i in 0..=8 {
            let new = apply(i, num);
            if new <= 9999 {
                stack.push(new);
            }
        }

        reachable.insert(num);
    }

    reachable.iter().sum()
}
