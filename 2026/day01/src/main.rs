use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("src/input.txt").unwrap();
    let input = parse_input(input.as_str());

    println!("part1 {:?}", part1(input.clone()));
    println!("part2 {:?}", part2(input.clone()));
}

type Input = HashMap<u32, u32>;

fn parse_input(input: &str) -> Input {
    let mut map = HashMap::new();

    for i in input
        .lines()
        .filter_map(|line| line.parse::<u32>().ok())
        .into_iter()
    {
        *map.entry(i).or_insert(0) += 1;
    }

    map
}

fn part1(input: Input) -> u32 {
    let mut maxs = vec![(0, 0), (0, 0), (0, 0)];

    for (k, v) in input.into_iter() {
        for (k2, i) in maxs.iter().enumerate().rev() {
            if v > i.1 {
                maxs[k2] = (k, v);
                break;
            }
        }
        maxs.sort_by(|a, b| b.1.cmp(&a.1));
    }

    maxs[0].0 * maxs[1].0 * maxs[2].0
}

fn part2(input: Input) -> u32 {
    let mut maxs = vec![
        (u32::MAX, u32::MAX),
        (u32::MAX, u32::MAX),
        (u32::MAX, u32::MAX),
    ];

    for (k, v) in input.into_iter() {
        for (k2, i) in maxs.iter().enumerate() {
            if v < i.1 {
                maxs[k2] = (k, v);
                break;
            }
        }
        maxs.sort_by(|a, b| b.1.cmp(&a.1));
    }

    maxs[0].0 * maxs[1].0 * maxs[2].0
}
