use itertools::Itertools;
use std::fs::File;
use std::io::Read;

fn convert_waypoint(c: char) -> i8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("invalid char received"),
    }
}

fn part_one() -> usize {
    let mut s = String::new();
    s.push('r');
    File::open("input.txt")
        .unwrap()
        .read_to_string(&mut s)
        .unwrap();

    s.chars()
        .map(convert_waypoint)
        .into_iter()
        .tuple_windows::<(_, _)>()
        .map(|(a, b)| {
            let delta = b - a;
            if delta <= 0 { delta + 6 } else { delta }
        })
        .map(|n| n as usize)
        .sum()
}

fn main() {
    println!("{}", part_one());
}
