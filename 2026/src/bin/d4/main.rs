fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

fn min_period(seq: &[u8]) -> usize {
    let mut len = 0;
    'outer: loop {
        len += 1;
        let mut base = seq[..len].to_vec();

        for chunk in seq.chunks(len) {
            for (i, chunk_ch) in chunk.iter().enumerate() {
                if *chunk_ch == b'?' {
                    continue;
                }
                match base[i] {
                    b'?' => base[i] = *chunk_ch,
                    base_ch if base_ch == *chunk_ch => continue,
                    base_ch if base_ch != *chunk_ch => continue 'outer,
                    _ => unreachable!(),
                }
            }
        }
        return len;
    }
}

fn solve_p1(s: &str) -> usize {
    s.lines().map(|seq| min_period(seq.as_bytes())).sum()
}

fn solve_p2(s: &str) -> usize {
    let seq: Vec<_> = s.bytes().filter(|&b| b != b'\n').collect();
    min_period(&seq)
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn sample_p1() {
        let sample = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        let solution = solve_p1(sample);
        assert_eq!(solution, 16)
    }

    #[test]
    fn sample_p2() {
        let sample = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        let solution = solve_p2(sample);
        assert_eq!(solution, 16)
    }
}
