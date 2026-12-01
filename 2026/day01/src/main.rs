use std::{cmp::Reverse, collections::HashMap, fs};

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
    {
        *map.entry(i).or_insert(0) += 1;
    }

    map
}

fn part1(input: Input) -> u32 {
    let mut entries: Vec<(u32, u32)> = input.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| Reverse(count));
    entries.iter().take(3).map(|&(k, _)| k).product()
}

fn part2(input: Input) -> u32 {
    let mut entries: Vec<(u32, u32)> = input.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| count);
    entries.iter().take(3).map(|&(k, _)| k).product()
}
