fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

fn solve_p1(s: &str) -> usize {
    let l = s.lines().count();

    let grid = s
        .chars()
        .filter_map(|ch| match ch {
            '#' => Some(true),
            '.' => Some(false),
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut count = 0;

    for (p, v) in grid.iter().enumerate() {
        if !v {
            continue;
        }

        let d = (l - 1 - p.rem_euclid(l), l - 1 - p.div_euclid(l));
        let lim = d.0.min(d.1);

        for i in 1..=lim {
            if grid[p + i] && grid[p + i * l] && grid[p + i + i * l] {
                count += 1;
            }
        }
    }

    count
}

fn solve_p2(s: &str) -> usize {
    let l = s.lines().count();

    let grid = s
        .chars()
        .filter_map(|ch| match ch {
            '#' => Some(true),
            '.' => Some(false),
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut count = 0;

    for (p, v) in grid.iter().enumerate() {
        if !v {
            continue;
        }

        let p = (p.rem_euclid(l), p.div_euclid(l));
        let lim = (l - 1 - p.0, l - 1 - p.1);

        for dx in 1..=lim.0 {
            for dy in 0..=lim.1 {
                let p1 = (p.0 + dx, p.1 + dy);
                if !grid[p1.0 + p1.1 * l] {
                    continue;
                }

                if (p1.0 < dy) || ((p1.1 + dx) >= l) {
                    continue;
                }
                let p2 = (p1.0 - dy, p1.1 + dx);
                if !grid[p2.0 + p2.1 * l] {
                    continue;
                }

                if (p2.0 < dx) || (p2.1 < dy) {
                    continue;
                }
                let p3 = (p2.0 - dx, p2.1 - dy);

                if !grid[p3.0 + p3.1 * l] {
                    continue;
                }

                assert!((p3.0 + dy, p3.1 - dx) == p);

                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn sample_p1() {
        assert_eq!(
            solve_p1(
                "#...#
.....
.....
.....
#...#
"
            ),
            1
        );
        assert_eq!(
            solve_p1(
                ".#..#
.....
.....
.#..#
.....
"
            ),
            1
        );
        assert_eq!(
            solve_p1(
                ".....
.....
.##..
.##..
.....
"
            ),
            1
        );
        assert_eq!(
            solve_p1(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            ),
            1
        );
        assert_eq!(
            solve_p1(
                "#..#
.##.
.##.
#..#
"
            ),
            2
        );
        assert_eq!(
            solve_p1(
                "#...#
.....
..#.#
.....
#.#.#
"
            ),
            2
        );
        assert_eq!(
            solve_p1(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
            ),
            2
        );
        assert_eq!(
            solve_p1(
                ".##..
.##.#
.....
#.##.
..##.
"
            ),
            2
        );
        assert_eq!(
            solve_p1(
                "#.#.#
.....
#.#.#
.....
#.#.#
"
            ),
            5
        );

        assert_eq!(
            solve_p1(
                "#####
#####
#####
#####
#####"
            ),
            30
        )
    }

    #[test]
    fn sample_p2() {
        assert_eq!(
            solve_p2(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            solve_p2(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );
        assert_eq!(
            solve_p2(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );
        assert_eq!(
            solve_p2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );
        assert_eq!(
            solve_p2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
        assert_eq!(
            solve_p2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
        assert_eq!(
            solve_p2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
        assert_eq!(
            solve_p2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
