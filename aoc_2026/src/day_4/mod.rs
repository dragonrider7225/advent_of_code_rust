use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub fn parse(c: u8) -> Result<Option<Self>, String> {
        match c {
            b'r' => Ok(Some(Self::Red)),
            b'o' => Ok(Some(Self::Orange)),
            b'y' => Ok(Some(Self::Yellow)),
            b'g' => Ok(Some(Self::Green)),
            b'b' => Ok(Some(Self::Blue)),
            b'v' => Ok(Some(Self::Violet)),
            b'?' => Ok(None),
            _ => Err(format!("Unknown color: {:?}", c as char)),
        }
    }
}

fn part1(input: &mut dyn BufRead) -> io::Result<usize> {
    input
        .lines()
        .map(|line| {
            line.and_then(|line| {
                line.bytes()
                    .map(Color::parse)
                    .enumerate()
                    .try_fold(
                        (1..=line.len()).map(|n| (n, vec![])).collect::<Vec<_>>(),
                        |mut acc, (position, c)| {
                            c.map(|c| {
                                let mut idx = 0;
                                while idx < acc.len() {
                                    let &mut (len, ref mut pattern) = &mut acc[idx];
                                    if position < len {
                                        pattern.push(c);
                                    } else {
                                        match (c, pattern[position % len]) {
                                            (Some(c), Some(p)) if c != p => {
                                                acc.remove(idx);
                                                continue;
                                            }
                                            (Some(_), None) => {
                                                pattern[position % len] = c;
                                            }
                                            _ => {}
                                        }
                                    }
                                    idx += 1;
                                }
                                acc
                            })
                            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
                        },
                    )
                    .map(|res| res[0].0)
            })
        })
        .sum()
}

fn part2(input: &mut dyn BufRead) -> io::Result<usize> {
    let barcode = input.lines().try_fold(String::new(), |mut acc, s| {
        s.map(|s| {
            acc.push_str(&s);
            acc
        })
    })?;
    barcode
        .bytes()
        .map(Color::parse)
        .enumerate()
        .try_fold(
            (1..=barcode.len()).map(|n| (n, vec![])).collect::<Vec<_>>(),
            |mut acc, (position, c)| {
                c.map(|c| {
                    let mut idx = 0;
                    while idx < acc.len() {
                        let &mut (len, ref mut pattern) = &mut acc[idx];
                        if position < len {
                            pattern.push(c);
                        } else {
                            match (c, pattern[position % len]) {
                                (Some(c), Some(p)) if c != p => {
                                    acc.remove(idx);
                                    continue;
                                }
                                (Some(_), None) => {
                                    pattern[position % len] = c;
                                }
                                _ => {}
                            }
                        }
                        idx += 1;
                    }
                    acc
                })
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            },
        )
        .map(|res| res[0].0)
}

pub(super) fn run() -> io::Result<()> {
    {
        println!("Year 2026 Day 4 Part 1");
        println!(
            "{:?}",
            part1(&mut BufReader::new(File::open("2026_04.txt")?))?
        );
    }
    {
        println!("Year 2026 Day 4 Part 2");
        println!(
            "{:?}",
            part2(&mut BufReader::new(File::open("2026_04.txt")?))?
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
        const TEST_DATA: &str = concat!(
            "rgbrgbrgbr\n",
            "?rv\n",
            "o??v???y\n",
            "??bg?v??\n",
            "??b?????\n",
            "???\n",
        );
        let expected = 16;
        let actual = part1(&mut Cursor::new(TEST_DATA))?;
        assert_eq!(expected, actual);
        Ok(())
    }

    #[test]
    fn test_part2() -> io::Result<()> {
        const TEST_DATA: &str = concat!(
            "rro??\n",
            "?g\n",
            "?g???\n",
            "??r?????\n",
            "??g?\n",
            "??\n",
            "yy?v?o\n",
            "???v\n",
            "b?g??\n",
            "?y??v?or\n",
            "????r?o\n",
            "??\n",
            "?????\n",
            "?r??v?r\n",
        );
        let expected = 16;
        let actual = part2(&mut Cursor::new(TEST_DATA))?;
        assert_eq!(expected, actual);
        Ok(())
    }
}
