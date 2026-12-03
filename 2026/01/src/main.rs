use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn part_one() -> usize {
    let v = &mut BufReader::new(File::open("input.txt").unwrap())
        .lines()
        .filter_map(|l| match l {
            Ok(n) => Some(n.parse::<usize>().unwrap()),
            Err(_) => None,
        })
        .collect::<Vec<_>>();

    v.sort();
    v.iter()
        .dedup_with_count()
        .sorted_by_key(|&(count, _)| -(count as isize))
        .take(3)
        .map(|(_, n)| *n)
        .product()
}

fn part_two() -> usize {
    let v = &mut BufReader::new(File::open("input.txt").unwrap())
        .lines()
        .filter_map(|l| match l {
            Ok(n) => Some(n.parse::<usize>().unwrap()),
            Err(_) => None,
        })
        .collect::<Vec<_>>();

    v.sort();
    v.iter()
        .dedup_with_count()
        .sorted_by_key(|&(count, _)| count)
        .take(3)
        .map(|(_, n)| *n)
        .product()
}

fn main() {
    println!("{}", part_two());
}
