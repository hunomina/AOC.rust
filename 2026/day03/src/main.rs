use std::fs;

fn main() {
    let input = fs::read_to_string("src/input.txt").unwrap();
    let input = parse_input(input.as_str());

    println!("part1 {:?}", part1(input.clone()));
    println!("part2 {:?}", part2(input.clone()));
}

type Input = Vec<Vec<bool>>;

fn parse_input(input: &str) -> Input {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()

    // could replace with a map containing only where cell = #, reduces time complexity
}

fn part1(input: Input) -> usize {
    solve(input, find_all_right_corners)
}

fn part2(input: Input) -> usize {
    solve(input, find_all_right_corners_part_2)
}

fn solve(
    input: Input,
    find_right_corners: fn(&Input, usize, usize) -> Vec<(usize, usize)>,
) -> usize {
    let mut total = 0;

    for i in 0..input.len() {
        for j in 0..input[i].len() {
            if input[i][j] {
                for right_corner in find_right_corners(&input, i, j) {
                    let (dx, dy) = direction_vector((i, j), right_corner);
                    let (i, j) = (i as isize, j as isize);
                    if exists(&input, i + dy, j - dx) // bottom corner
                     && exists(&input, i + dx + dy, j - dx + dy) // diagonal corner
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    total
}

fn find_all_right_corners(input: &Input, i: usize, j: usize) -> Vec<(usize, usize)> {
    let mut corners = Vec::new();

    for y in j + 1..input[i].len() {
        if input[i][y] {
            corners.push((i, y));
        }
    }

    corners
}

fn find_all_right_corners_part_2(input: &Input, i: usize, j: usize) -> Vec<(usize, usize)> {
    let mut corners = Vec::new();

    for x in i..input.len() {
        for y in j + 1..input[x].len() {
            if input[x][y] && (x != i || y != j) {
                corners.push((x, y));
            }
        }
    }

    corners
}

fn exists(input: &Input, i: isize, j: isize) -> bool {
    usize::try_from(i)
        .ok()
        .and_then(|i| input.get(i))
        .and_then(|row| usize::try_from(j).ok().and_then(|j| row.get(j)))
        .copied()
        .unwrap_or(false)
}

fn direction_vector(left_corner: (usize, usize), right_corner: (usize, usize)) -> (isize, isize) {
    let dx = right_corner.0 as isize - left_corner.0 as isize;
    let dy = right_corner.1 as isize - left_corner.1 as isize;
    (dx, dy)
}
