fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

fn solve_p1(_s: &str) -> usize {
    todo!()
}

fn solve_p2(_s: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod test {
    use crate::*;

    const SAMPLE: &str = "";

    #[test]
    fn sample_p1() {
        assert_eq!(solve_p1(SAMPLE), todo!())
    }

    #[test]
    fn sample_p2() {
        assert_eq!(solve_p2(SAMPLE), todo!())
    }
}
