use std::{collections::HashSet, mem::swap};

fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

fn solve_p1(s: &str) -> i64 {
    let mut acc = 2026;

    for line in s.lines() {
        let exp = line.strip_prefix("acc = ").unwrap();

        let tokens = exp.split(" ").collect::<Vec<_>>();

        if tokens.len() > 5 {
            let cmp_val = tokens[6].parse::<i64>().unwrap();
            let cmp_op = tokens[5];

            match cmp_op {
                "<" => {
                    if acc >= cmp_val {
                        continue;
                    }
                }
                ">" => {
                    if acc <= cmp_val {
                        continue;
                    }
                }
                _ => unreachable!(),
            }
        }

        let op = tokens[1];

        if tokens[0] == "acc" {
            let val = tokens[2].parse::<i64>().unwrap();
            if op == "+" {
                acc += val;
            } else {
                acc -= val;
            }
        } else {
            let val = tokens[0].parse::<i64>().unwrap();
            if op == "+" {
                acc += val;
            } else {
                acc = val - acc;
            }
        }
    }

    acc
}

fn solve_p2(s: &str) -> i64 {
    let mut ids = vec![(2026, 2026)];
    let mut buf = vec![];

    for line in s.lines().rev() {
        let exp = line.strip_prefix("acc = ").unwrap();
        let tokens = exp.split(" ").collect::<Vec<_>>();
        let op = tokens[1];
        let rev = tokens[0] == "acc";
        let val = if rev {
            tokens[2].parse::<i64>().unwrap()
        } else {
            tokens[0].parse::<i64>().unwrap()
        };
        let cond = tokens.len() > 5;
        let cmp_val = tokens.get(6).unwrap_or(&"0").parse::<i64>().unwrap();
        let cmp_op = tokens.get(5).unwrap_or(&"");

        for id in &ids {
            let pre = if rev {
                if op == "+" {
                    (id.0 - val, id.1 - val)
                } else {
                    (id.0 + val, id.1 + val)
                }
            } else {
                if op == "+" {
                    (id.0 - val, id.1 - val)
                } else {
                    (val - id.1, val - id.0)
                }
            };

            if cond {
                match *cmp_op {
                    "<" => {
                        if pre.0 < cmp_val && pre.1 < cmp_val {
                            buf.push(pre);
                        }

                        if pre.0 < cmp_val && pre.1 >= cmp_val {
                            buf.push((pre.0, cmp_val - 1));
                        }

                        if id.0 >= cmp_val && id.1 >= cmp_val {
                            buf.push(*id);
                        }

                        if id.0 < cmp_val && id.1 >= cmp_val {
                            buf.push((cmp_val, id.1));
                        }
                    }
                    ">" => {
                        if pre.0 > cmp_val && pre.1 > cmp_val {
                            buf.push(pre);
                        }

                        if pre.0 <= cmp_val && pre.1 > cmp_val {
                            buf.push((cmp_val + 1, pre.1));
                        }

                        if id.0 <= cmp_val && id.1 <= cmp_val {
                            buf.push(*id);
                        }

                        if id.0 <= cmp_val && id.1 > cmp_val {
                            buf.push((id.0, cmp_val));
                        }
                    }
                    _ => unreachable!(),
                }
            } else {
                buf.push(pre);
            }
        }

        buf.sort();

        ids.clear();

        let mut i = 0;
        let mut j = 1;

        while i < buf.len() {
            let (a, mut c) = buf[i];

            while j < buf.len() && (c + 1) >= buf[j].0 {
                c = buf[j].1;
                j += 1;
            }

            ids.push((a, c));
            i = j;
            j = i + 1;
        }

        buf.clear();
    }

    ids.into_iter().map(|(a, b)| b - a + 1).sum()
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn sample_p1() {
        let sample = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let solution = solve_p1(sample);
        assert_eq!(solution, 3545)
    }

    #[test]
    fn sample_p2() {
        let sample = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let solution = solve_p2(sample);
        assert_eq!(solution, 40)
    }
}
