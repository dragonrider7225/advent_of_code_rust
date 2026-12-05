use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead, BufReader},
    ops::{Add, AddAssign, Sub},
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Add<usize> for Waypoint {
    type Output = Self;

    fn add(mut self, rhs: usize) -> Self::Output {
        self += rhs;
        self
    }
}

impl AddAssign<usize> for Waypoint {
    fn add_assign(&mut self, rhs: usize) {
        *self = match (*self as u8) + ((rhs % 6) as u8) {
            0 | 6 => Self::Red,
            1 | 7 => Self::Orange,
            2 | 8 => Self::Yellow,
            3 | 9 => Self::Green,
            4 | 10 => Self::Blue,
            5 => Self::Violet,
            n => unreachable!("{n} cannot be the sum of (0..6)+(0..6)"),
        };
    }
}

impl Sub for Waypoint {
    type Output = usize;

    fn sub(self, rhs: Self) -> Self::Output {
        let this = self as u8 as usize;
        let rhs = rhs as u8 as usize;
        if this > rhs {
            this - rhs
        } else {
            this + 6 - rhs
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(color: char) -> Result<Self, Self::Error> {
        match color {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Unknown waypoint color: {color:?}")),
        }
    }
}

fn part1(input: &mut dyn BufRead) -> io::Result<usize> {
    Ok(input
        .lines()
        .try_fold((0, Waypoint::Red), |acc, target| {
            target.and_then(|line| {
                line.chars().try_fold(acc, |(distance, waypoint), target| {
                    Waypoint::try_from(target)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
                        .map(|target| {
                            let step = target - waypoint;
                            #[cfg(debug_assertions)]
                            eprintln!("{step} steps from {waypoint:?} to {target:?}");
                            (distance + step, target)
                        })
                })
            })
        })?
        .0)
}

fn part2(input: &mut dyn BufRead) -> io::Result<usize> {
    let mut instruction_counts = input
        .lines()
        .map(|line| {
            line.and_then(|line| {
                line.chars()
                    .map(|c| {
                        Waypoint::try_from(c)
                            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
                    })
                    .try_fold(HashMap::new(), |mut acc, instruction| {
                        instruction.map(|instruction| {
                            *acc.entry(instruction).or_insert(0) += 1;
                            acc
                        })
                    })
            })
        })
        .reduce(|left, right| -> io::Result<HashMap<_, _>> {
            let mut left = left?;
            let right = right?;
            right.into_iter().for_each(|(instruction, count)| {
                *left.entry(instruction).or_insert(0) += count;
            });
            Ok(left)
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "No input received"))??;
    let mut num_steps = 0;
    let mut waypoint = Waypoint::Red;
    let mut next_waypoint = waypoint;
    while !instruction_counts.is_empty() {
        match instruction_counts.remove(&next_waypoint) {
            None | Some(0) => {}
            Some(count) => {
                num_steps += next_waypoint - waypoint + 6 * (count - 1);
                waypoint = next_waypoint;
            }
        }
        next_waypoint += 5;
    }
    Ok(num_steps)
}

pub(super) fn run() -> io::Result<()> {
    {
        println!("Year 2026 Day 2 Part 1");
        println!(
            "{:?}",
            part1(&mut BufReader::new(File::open("2026_02.txt")?))?
        );
    }
    {
        println!("Year 2026 Day 2 Part 2");
        println!(
            "{:?}",
            part2(&mut BufReader::new(File::open("2026_02.txt")?))?
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn test_part1() -> io::Result<()> {
        const TEST_DATA_1: &str = "obbvb\n";
        let expected = 16;
        let actual = part1(&mut Cursor::new(TEST_DATA_1))?;
        assert_eq!(expected, actual, "{}", TEST_DATA_1);

        const TEST_DATA_2: &str = "roygbv\n";
        let expected = 11;
        let actual = part1(&mut Cursor::new(TEST_DATA_2))?;
        assert_eq!(expected, actual, "{}", TEST_DATA_2);

        const TEST_DATA_3: &str = "vbgyor\n";
        let expected = 30;
        let actual = part1(&mut Cursor::new(TEST_DATA_3))?;
        assert_eq!(expected, actual, "{}", TEST_DATA_3);

        const TEST_DATA_4: &str = "vvvvvv\n";
        let expected = 35;
        let actual = part1(&mut Cursor::new(TEST_DATA_4))?;
        assert_eq!(expected, actual, "{}", TEST_DATA_4);
        Ok(())
    }

    #[test]
    fn test_part2() -> io::Result<()> {
        const TEST_DATA_1: &str = "rybryb\n";
        let expected = 32;
        let actual = part2(&mut Cursor::new(TEST_DATA_1))?;
        assert_eq!(expected, actual);

        const TEST_DATA_2: &str = "vrvbvg\n";
        let expected = 33;
        let actual = part2(&mut Cursor::new(TEST_DATA_2))?;
        assert_eq!(expected, actual);

        const TEST_DATA_3: &str = "groovyyoyo\n";
        let expected = 55;
        let actual = part2(&mut Cursor::new(TEST_DATA_3))?;
        assert_eq!(expected, actual);

        const TEST_DATA_4: &str = "roygbvroygbvroygbv\n";
        let expected = 103;
        let actual = part2(&mut Cursor::new(TEST_DATA_4))?;
        assert_eq!(expected, actual);

        Ok(())
    }
}
