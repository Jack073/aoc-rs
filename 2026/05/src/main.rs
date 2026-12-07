use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

struct Looper<const N: usize> {
    buf: [usize; N],
    finished: bool,
    lim: usize,
}

impl<const N: usize> Iterator for Looper<N> {
    type Item = [usize; N];

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let b = self.buf;
        let mut pos = N - 1;
        if self.buf[pos] == self.lim - 1 {
            if pos == 0 {
                self.finished = true;
                return Some(b);
            }
            self.buf[pos] = 0;
            pos -= 1;
            self.buf[pos] += 1;
            while self.buf[pos] == self.lim {
                if pos == 0 {
                    self.finished = true;
                    return Some(b);
                }
                self.buf[pos] = 0;
                pos -= 1;
                self.buf[pos] += 1;
            }
        } else {
            self.buf[pos] += 1;
        }

        Some(b)
    }
}

enum Ops {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

impl From<&str> for Ops {
    fn from(value: &str) -> Self {
        match value.chars().nth(1) {
            Some('b') => Self::Bksp,
            Some('o') => Self::Oct,
            Some('*') => Self::Multiply(
                value
                    .chars()
                    .filter(|c| match c {
                        '*' | '[' | ']' => false,
                        _ => true,
                    })
                    .collect::<String>()
                    .parse::<usize>()
                    .unwrap(),
            ),
            Some('/') => Self::Divide(
                value
                    .chars()
                    .filter(|c| match c {
                        '/' | '[' | ']' => false,
                        _ => true,
                    })
                    .collect::<String>()
                    .parse::<usize>()
                    .unwrap(),
            ),
            Some('0'..='9') => match value
                .strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .split_once("->")
            {
                Some((from, to)) => Self::Replace(String::from(from), String::from(to)),
                None => Self::Append(
                    value
                        .chars()
                        .filter(|c| match c {
                            '[' | ']' => false,
                            _ => true,
                        })
                        .collect::<String>()
                        .parse::<usize>()
                        .unwrap(),
                ),
            },
            _ => unreachable!(),
        }
    }
}

impl Ops {
    fn apply(&self, cur: usize) -> usize {
        match self {
            Ops::Append(n) => (cur * 10) + n,
            Ops::Multiply(n) => cur * n,
            Ops::Divide(n) => cur / n,
            Ops::Replace(a, b) => {
                let c = (cur.to_string().replace(a, b)).parse::<usize>().unwrap();
                if cur != 0 {
                    // println!("replace {cur} to {c} '{a}' '{b}'");
                }
                c
            }
            Ops::Oct => format!("{cur:o}").parse::<usize>().unwrap(),
            Ops::Bksp => cur / 10,
        }
    }
}

fn part_one() -> usize {
    let mut s = String::new();
    File::open("input.txt")
        .unwrap()
        .read_to_string(&mut s)
        .unwrap();

    let mut rules = s.split(' ').map(|n| n.into()).collect::<Vec<Ops>>();
    // Add noop rule to count as no button press
    rules.push(Ops::Multiply(1));

    Looper {
        buf: [0; 3],
        finished: false,
        lim: rules.len(),
    }
    .into_iter()
    .map(|n| n.iter().fold(0, |acc, v| rules[*v].apply(acc)))
    .collect::<HashSet<_>>()
    .iter()
    .sum()
}

fn main() {
    println!("{}", part_one());
}
