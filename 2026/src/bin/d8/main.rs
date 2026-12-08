fn main() {
    println!("part 1: {}", solve_p1());
    println!("part 2: {}", solve_p2());
}

fn solve_p1() -> String {
    let seed = &"hqrnpjkg";
    let pass_offset = 1244;
    let pass_length = 16;

    let mut phrase = seed.to_string();

    let mut steps = 0;

    while phrase.len() < (pass_offset + pass_length) {
        let segment = &phrase[steps..=2 * steps].chars().rev().collect::<String>();

        phrase.push_str(segment);

        steps += 1;
    }

    phrase[pass_offset - 1..(pass_offset - 1 + pass_length)].to_string()
}

fn reduce(n: u128) -> u128 {
    if n < 8 {
        return n;
    }

    let mut step = 1;

    while 8 + step * (step + 1) / 2 <= n {
        step += 1;
    }

    let start = 8 + step * (step - 1) / 2;
    let offset = n - start;

    reduce(2 * (step - 1) - offset)
}

fn solve_p2() -> String {
    let seed: Vec<_> = "hqrnpjkg".chars().collect();
    let pass_offset: u128 = 100000000001244;
    let pass_length: usize = 16;

    let mut password = vec![' '; 16];

    for i in 0..pass_length {
        let m = pass_offset - 1 + i as u128;
        password[i] = seed[reduce(m) as usize];
    }

    password.into_iter().collect()
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn reduces() {
        assert_eq!(reduce(8), 0);

        assert_eq!(reduce(9), 2);
        assert_eq!(reduce(10), 1);

        assert_eq!(reduce(11), 4);
        assert_eq!(reduce(12), 3);
        assert_eq!(reduce(13), 2);

        assert_eq!(reduce(14), 6);
        assert_eq!(reduce(15), 5);
        assert_eq!(reduce(16), 4);
        assert_eq!(reduce(17), 3);

        assert_eq!(reduce(18), reduce(8));
        assert_eq!(reduce(19), 7);
        assert_eq!(reduce(20), 6);
        assert_eq!(reduce(21), 5);
        assert_eq!(reduce(22), 4);

        assert_eq!(reduce(23), reduce(10));
        assert_eq!(reduce(24), reduce(9));
        assert_eq!(reduce(25), reduce(8));
        assert_eq!(reduce(26), 7);
        assert_eq!(reduce(27), 6);
        assert_eq!(reduce(28), 5);
    }
}
