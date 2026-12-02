use std::{collections::HashMap, fs, str::Chars};

fn main() {
    let input = fs::read_to_string("src/input.txt").unwrap();
    let input = parse_input(input.as_str());

    println!("part1 {:?}", part1(input.clone()));
    println!("part2 {:?}", part2(input.clone()));
}

type Input<'a> = Chars<'a>;

fn parse_input<'a>(input: &'a str) -> Input<'a> {
    input.chars()
}

fn part1(input: Input) -> usize {
    let mut position = 'r';
    let mut total_distance = 0;

    for c in input {
        total_distance += distance_matrics(position, c);
        position = c;
    }
    total_distance
}

fn part2(input: Input) -> usize {
    let mut map = HashMap::new();
    for c in input {
        *map.entry(c).or_insert(0) += 1;
    }

    let mut position = 'r';
    let mut total_distance = 0;

    for to in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(&count) = map.get(&to) {
            for _ in 0..count {
                total_distance += distance_matrics(position, to);
                position = to;
            }
        }
    }

    // roygbv
    // r
    // v
    // b
    // g
    // y
    // o

    total_distance
}

fn distance_matrics(from: char, to: char) -> usize {
    match from {
        'r' => match to {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid character"),
        },
        'o' => match to {
            'r' => 5,
            'o' => 6,
            'y' => 1,
            'g' => 2,
            'b' => 3,
            'v' => 4,
            _ => panic!("Invalid character"),
        },
        'y' => match to {
            'r' => 4,
            'o' => 5,
            'y' => 6,
            'g' => 1,
            'b' => 2,
            'v' => 3,
            _ => panic!("Invalid character"),
        },
        'g' => match to {
            'r' => 3,
            'o' => 4,
            'y' => 5,
            'g' => 6,
            'b' => 1,
            'v' => 2,
            _ => panic!("Invalid character"),
        },
        'b' => match to {
            'r' => 2,
            'o' => 3,
            'y' => 4,
            'g' => 5,
            'b' => 6,
            'v' => 1,
            _ => panic!("Invalid character"),
        },
        'v' => match to {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!("Invalid character"),
        },
        _ => panic!("Invalid character"),
    }
}
