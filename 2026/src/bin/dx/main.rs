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


    #[test]
    fn sample_p1() {
        let sample = "";
        let solution = solve_p1(sample);
        assert_eq!(solution, 0)
    }

    #[test]
    fn sample_p2() {
        let sample = "";
        let solution = solve_p2(sample);
        assert_eq!(solution, 0)
    }
}
