use std::fs::File;
use std::io::{BufRead, BufReader};

fn part_one() -> usize {
    let map: Vec<Vec<bool>> = BufReader::new(File::open("input.txt").unwrap())
        .lines()
        .map(|line| line.unwrap().chars().map(|c| c == '#').collect())
        .collect();

    let height = map.len();
    let width = map[0].len();

    (0..height)
        .map(|y| {
            (0..width)
                .filter(|x| map[y][*x])
                .map(|x| {
                    (x + 1..width)
                        .filter(|x2| y + (x2 - x) < height)
                        .filter(|x2| map[y][*x2])
                        .map(|x2| x2 - x)
                        .filter(|delta| map[y + delta][x] && map[y + delta][delta + x])
                        .map(|n| n)
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

fn main() {
    println!("{}", part_one());
}
