use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead, BufReader},
};

fn read_ids(input: &mut dyn BufRead) -> io::Result<HashMap<u32, usize>> {
    input
        .lines()
        .map(|line| {
            line.and_then(|line| {
                line.parse::<u32>()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            })
        })
        .try_fold(HashMap::new(), |mut acc, id| {
            id.map(|id| {
                *acc.entry(id).or_insert(0) += 1;
                acc
            })
        })
}

fn part1(input: &mut dyn BufRead) -> io::Result<u32> {
    let mut id_counts = read_ids(input)?.into_iter().collect::<Vec<_>>();
    id_counts.sort_unstable_by_key(|&(_id, count)| count);
    Ok(id_counts
        .last_chunk::<3>()
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Input contains only {} unique ids", id_counts.len()),
            )
        })?
        .iter()
        .map(|&(id, _count)| id)
        .product())
}

fn part2(input: &mut dyn BufRead) -> io::Result<u32> {
    let mut id_counts = read_ids(input)?.into_iter().collect::<Vec<_>>();
    id_counts.sort_unstable_by_key(|&(_id, count)| count);
    Ok(id_counts
        .first_chunk::<3>()
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Input contains only {} unique ids", id_counts.len()),
            )
        })?
        .iter()
        .map(|&(id, _count)| id)
        .product())
}

pub(super) fn run() -> io::Result<()> {
    {
        println!("Year 2026 Day 1 Part 1");
        println!(
            "{}",
            part1(&mut BufReader::new(File::open("2026_01.txt")?))?
        );
    }
    {
        println!("Year 2026 Day 1 Part 2");
        println!(
            "{:?}",
            part2(&mut BufReader::new(File::open("2026_01.txt")?))?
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
        const TEST_DATA: &str =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        let expected = 186_276;
        let actual = part1(&mut Cursor::new(TEST_DATA))?;
        assert_eq!(expected, actual);
        Ok(())
    }

    #[test]
    fn test_part2() -> io::Result<()> {
        const TEST_DATA: &str =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        let expected = 193_050;
        let actual = part2(&mut Cursor::new(TEST_DATA))?;
        assert_eq!(expected, actual);
        Ok(())
    }
}
