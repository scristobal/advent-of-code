fn main() {
    let s = include_str!("input.txt");

    println!("part 1: {}", solve_p1(s));
    println!("part 2: {}", solve_p2(s));
}

fn grid(s: &str) -> (Vec<u8>, usize) {
    let l = s.lines().count() + 2;
    let mut grid = vec![b'#'; l * l];

    for (y, line) in s.lines().enumerate() {
        let start = 1 + (y + 1) * l;
        grid[start..start + line.len()].copy_from_slice(line.as_bytes());
    }

    (grid, l)
}

fn solve_p1(s: &str) -> usize {
    let (mut grid, l) = grid(s);

    forward(&mut grid, l);

    time(&grid, l)
}

fn connects_up(shape: u8) -> bool {
    b"|LJ".contains(&shape)
}

fn connects_down(shape: u8) -> bool {
    b"|F7".contains(&shape)
}

fn connects_left(shape: u8) -> bool {
    b"-J7".contains(&shape)
}

fn connects_right(shape: u8) -> bool {
    b"-FL".contains(&shape)
}

fn forward(grid: &mut [u8], l: usize) {
    let mut changed = true;

    while changed {
        changed = false;

        for i in 0..grid.len() {
            if grid[i] == b'.'
                && let [shape] = options(i, grid, l)[..]
            {
                grid[i] = shape;
                changed = true;
            }
        }
    }
}

fn options(i: usize, grid: &[u8], l: usize) -> Vec<u8> {
    let [shape_up, shape_down, shape_left, shape_right] =
        [grid[i - l], grid[i + l], grid[i - 1], grid[i + 1]];

    let fits = |&shape: &u8| {
        (shape_up == b'.' || connects_up(shape) == connects_down(shape_up))
            && (shape_down == b'.' || connects_down(shape) == connects_up(shape_down))
            && (shape_left == b'.' || connects_left(shape) == connects_right(shape_left))
            && (shape_right == b'.' || connects_right(shape) == connects_left(shape_right))
    };

    (*b"|-F7LJ").into_iter().filter(fits).collect()
}

fn solve_p2(s: &str) -> usize {
    let (grid, l) = grid(s);

    let grid = search(grid, l);

    time(&grid, l)
}

fn search(grid: Vec<u8>, l: usize) -> Vec<u8> {
    let mut stack = vec![grid];

    while let Some(mut grid) = stack.pop() {
        forward(&mut grid, l);

        if has_small_loop(&grid, l) || all_options(&grid, l).any(|(_, shapes)| shapes.is_empty()) {
            continue;
        }

        if !grid.contains(&b'.') {
            return grid;
        }

        stack.extend(guess(&grid, l));
    }

    unreachable!()
}

fn has_small_loop(grid: &[u8], l: usize) -> bool {
    let total = grid.iter().filter(|shape| **shape != b'#').count();
    let mut seen = vec![false; grid.len()];

    (0..grid.len()).filter(|&i| grid[i] != b'#').any(|start| {
        let (mut prev, mut curr, mut len) = (start, start, 0);

        while let Some(next) = follow(prev, curr, grid, l)
            && !seen[curr]
        {
            seen[curr] = true;
            len += 1;
            (prev, curr) = (curr, next);
        }

        curr == start && (1..total).contains(&len)
    })
}

fn all_options(grid: &[u8], l: usize) -> impl Iterator<Item = (usize, Vec<u8>)> {
    (0..grid.len())
        .filter(|&i| grid[i] == b'.')
        .map(move |i| (i, options(i, grid, l)))
}

fn follow(prev: usize, curr: usize, grid: &[u8], l: usize) -> Option<usize> {
    let shape = grid[curr];

    let [curr_up, curr_down, curr_left, curr_right] = [curr - l, curr + l, curr - 1, curr + 1];

    if connects_up(shape) && curr_up != prev {
        Some(curr_up)
    } else if connects_down(shape) && curr_down != prev {
        Some(curr_down)
    } else if connects_left(shape) && curr_left != prev {
        Some(curr_left)
    } else if connects_right(shape) && curr_right != prev {
        Some(curr_right)
    } else {
        None
    }
}

fn guess(grid: &[u8], l: usize) -> Vec<Vec<u8>> {
    let (i, shapes) = all_options(grid, l)
        .min_by_key(|(_, shapes)| shapes.len())
        .unwrap();

    shapes
        .into_iter()
        .map(|shape| {
            let mut grid = grid.to_vec();
            grid[i] = shape;
            grid
        })
        .collect()
}

fn time(grid: &[u8], l: usize) -> usize {
    let time_tile = |(i, shape): (usize, &u8)| {
        let trace = match shape {
            b'|' => 2,
            b'-' => 3,
            b'F' => 5,
            b'7' => 7,
            b'L' => 11,
            b'J' => 13,
            _ => return 0,
        };

        let (x, y) = (i % l, i / l);
        let factor = 1 + (y - 1) + (x - 1) * 1000;

        trace * factor
    };

    grid.iter().enumerate().map(time_tile).sum()
}

#[cfg(test)]
mod test {
    use crate::*;

    const TINY: &str = "F-7
|#|
L-J";

    const SMALL: &str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    const LARGE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn sample_p1() {
        assert_eq!(solve_p1(LARGE), 1853455)
    }

    #[test]
    fn sample_p1b() {
        assert_eq!(solve_p1(TINY), 50104)
    }

    #[test]
    fn sample_p2() {
        assert_eq!(solve_p2(SMALL), 662985)
    }

    #[test]
    fn sample_p2b() {
        assert_eq!(solve_p2(LARGE), 2663193)
    }
}
