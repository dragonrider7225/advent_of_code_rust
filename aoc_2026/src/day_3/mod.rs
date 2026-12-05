use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tile {
    Tree,
    Ground,
}

impl TryFrom<u8> for Tile {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'.' => Ok(Self::Ground),
            b'#' => Ok(Self::Tree),
            _ => Err(format!("Unknown tile: {:?}", value as char)),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Grid {
    rows: Vec<Vec<Tile>>,
}

impl Grid {
    fn read(input: &mut dyn BufRead) -> io::Result<Grid> {
        input
            .lines()
            .map(|line| {
                line.and_then(|line| {
                    line.bytes()
                        .map(Tile::try_from)
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
                })
            })
            .collect::<io::Result<Vec<_>>>()
            .map(|rows| Self { rows })
    }
}

fn part1(input: &mut dyn BufRead) -> io::Result<usize> {
    let grid = Grid::read(input)?;
    let rows = &grid.rows;
    Ok(rows
        .iter()
        .enumerate()
        .flat_map(move |(top_row_idx, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tile)| tile == Tile::Tree)
                .flat_map(move |(left_col_idx, _)| {
                    row[left_col_idx..]
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter(|&(_, &tile)| tile == Tile::Tree)
                        .take_while(move |&(size, _)| top_row_idx + size < (&rows).len())
                        .filter(move |(size, _)| {
                            let bottom_row = &rows[top_row_idx + size];
                            bottom_row[left_col_idx] == Tile::Tree
                                && bottom_row[left_col_idx + size] == Tile::Tree
                        })
                })
        })
        .count())
}

fn part2(input: &mut dyn BufRead) -> io::Result<usize> {
    let grid = Grid::read(input)?;
    let rows = &grid.rows;
    Ok(rows
        .iter()
        .enumerate()
        .flat_map(move |(top_row_idx, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tile)| tile == Tile::Tree)
                .flat_map(move |(left_col_idx, _)| {
                    rows[top_row_idx..]
                        .iter()
                        .take(left_col_idx + 1)
                        .enumerate()
                        .flat_map(move |(delta_row, row)| {
                            row[left_col_idx..].iter()
                                .enumerate()
                                .take(rows.len() - top_row_idx - delta_row)
                                .skip(1)
                                .filter_map(move |(delta_col, &tile)| {
                                    (tile == Tile::Tree).then_some((delta_col, delta_row))
                                })
                        })
                        .filter(|&delta| delta != (0, 0))
                        .filter(move |&(delta_col, delta_row)| {
                            #[cfg(debug_assertions)]
                            eprintln!("Checking square with coordinates ({left_col_idx},{top_row_idx}), ({},{}), ({}, {}), ({}, {})", left_col_idx + delta_col, top_row_idx + delta_row, left_col_idx - delta_row, top_row_idx + delta_col, left_col_idx + delta_col - delta_row, top_row_idx + delta_row + delta_col);
                            rows[top_row_idx + delta_col][left_col_idx - delta_row] == Tile::Tree
                        })
                        .filter(move |&(delta_col, delta_row)| {
                            rows[top_row_idx + delta_row + delta_col]
                                [left_col_idx + delta_col - delta_row]
                                == Tile::Tree
                        })
                })
        })
        .count())
}

pub(super) fn run() -> io::Result<()> {
    {
        println!("Year 2026 Day 3 Part 1");
        println!(
            "{:?}",
            part1(&mut BufReader::new(File::open("2026_03.txt")?))?
        );
    }
    {
        println!("Year 2026 Day 3 Part 2");
        println!(
            "{:?}",
            part2(&mut BufReader::new(File::open("2026_03.txt")?))?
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
        const TEST_DATA_1: &[&str] = &[
            "#...#\n.....\n.....\n.....\n#...#\n",
            ".#..#\n.....\n.....\n.#..#\n.....\n",
            ".....\n.....\n.##..\n.##..\n.....\n",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n",
        ];
        let expected = 1;
        for test_data in TEST_DATA_1 {
            let actual = part1(&mut Cursor::new(test_data))?;
            assert_eq!(expected, actual);
        }

        const TEST_DATA_2: &[&str] = &[
            "#..#\n.##.\n.##.\n#..#\n",
            "#...#\n.....\n..#.#\n.....\n#.#.#\n",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
            ".##..\n.##.#\n.....\n#.##.\n..##.\n",
        ];
        let expected = 2;
        for test_data in TEST_DATA_2 {
            let actual = part1(&mut Cursor::new(test_data))?;
            assert_eq!(expected, actual);
        }

        const TEST_DATA_3: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n";
        let expected = 5;
        let actual = part1(&mut Cursor::new(TEST_DATA_3))?;
        assert_eq!(expected, actual);

        const TEST_DATA_4: &str = "#####\n#####\n#####\n#####\n#####\n";
        let expected = 30;
        let actual = part1(&mut Cursor::new(TEST_DATA_4))?;
        assert_eq!(expected, actual);

        Ok(())
    }

    #[test]
    fn test_part2() -> io::Result<()> {
        const TEST_DATA_1: &[&str] = &[
            "#...#\n.....\n.....\n.....\n#...#\n",
            ".#...\n....#\n.....\n#....\n...#.\n",
            "..#..\n.....\n#...#\n.....\n..#..\n",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
        ];
        let expected = 1;
        for test_data in TEST_DATA_1 {
            let actual = part2(&mut Cursor::new(test_data))?;
            assert_eq!(expected, actual);
        }
        eprintln!("All test cases with 1 square passed");

        const TEST_DATA_2: &[&str] = &[
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
        ];
        let expected = 6;
        for test_data in TEST_DATA_2 {
            let actual = part2(&mut Cursor::new(test_data))?;
            assert_eq!(expected, actual);
        }
        eprintln!("All test cases with 6 squares passed");

        const TEST_DATA_3: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n";
        let expected = 5;
        let actual = part2(&mut Cursor::new(TEST_DATA_3))?;
        assert_eq!(expected, actual);
        eprintln!("Test case with 5 squares passed");

        const TEST_DATA_4: &str = "#######\n#######\n#######\n#######\n#######\n#######\n#######\n";
        let expected = 196;
        let actual = part2(&mut Cursor::new(TEST_DATA_4))?;
        assert_eq!(expected, actual);
        eprintln!("Test case with 196 squares passed");

        Ok(())
    }
}
