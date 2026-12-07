use std::{
    collections::HashSet,
    fmt::{self, Display, Formatter},
    fs::File,
    hash::Hash,
    io::{self, BufRead, BufReader},
    str::FromStr,
};

enum Button {
    Literal(String),
    Multiply(usize),
    Divide(usize),
    Substitute { from: String, to: String },
    ToOctal,
    Backspace,
}

impl Button {
    pub fn apply(&self, n: &Number) -> Number {
        match self {
            Self::Literal(l) => {
                let s = n.to_string().unwrap();
                let res = if s == "0" { l.to_owned() } else { s + l };
                if res.len() > 4 {
                    #[cfg(debug_assertions)]
                    eprintln!("Button {self} causes {n:?} to exceed four digits");
                    n.clone()
                } else {
                    Number::String(res)
                }
            }
            Self::Multiply(f) => {
                let res = n.to_usize().unwrap() * f;
                if res > 9999 {
                    #[cfg(debug_assertions)]
                    eprintln!("Button {self} causes {n:?} to exceed four digits");
                    n.clone()
                } else {
                    Number::Usize(res)
                }
            }
            Self::Divide(f) => {
                let n = n.to_usize().unwrap();
                Number::Usize(n / f)
            }
            Self::Substitute { from, to } => {
                let res = n.to_string().unwrap().replace(from, to);
                if res.len() > 4 {
                    #[cfg(debug_assertions)]
                    eprintln!("Button {self} causes {n:?} to exceed four digits");
                    n.clone()
                } else {
                    Number::String(res)
                }
            }
            Self::ToOctal => {
                let res = format!("{:o}", n.to_usize().unwrap());
                if res.len() > 4 {
                    #[cfg(debug_assertions)]
                    eprintln!("Button {self} causes {n:?} to exceed four digits");
                    n.clone()
                } else {
                    Number::String(res)
                }
            }
            Self::Backspace => {
                let n = n.to_usize().unwrap();
                Number::Usize(n / 10)
            }
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Literal(l) => write!(f, "[{l}]"),
            Self::Multiply(n) => write!(f, "[*{n}]"),
            Self::Divide(n) => write!(f, "[/{n}]"),
            Self::Substitute { from, to } => write!(f, "[{from}->{to}]"),
            Self::ToOctal => write!(f, "[oct]"),
            Self::Backspace => write!(f, "[bksp]"),
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some(("", end)) = s.split_once('[') else {
            return Err(format!("{s:?}: Button must start with '['"));
        };
        let Some((label, "")) = end.split_once(']') else {
            return Err(format!("{s:?}: Button must end with ']'"));
        };
        if "oct" == label {
            Ok(Self::ToOctal)
        } else if "bksp" == label {
            Ok(Self::Backspace)
        } else if let Some(("", value)) = label.split_once('*') {
            if let Ok(n) = value.parse() {
                Ok(Self::Multiply(n))
            } else {
                Err(format!("{s:?}: Multiply button must multiply by a number"))
            }
        } else if let Some(("", value)) = label.split_once("/") {
            if let Ok(n) = value.parse() {
                Ok(Self::Divide(n))
            } else {
                Err(format!("{s:?}: Divide button must divide by a number"))
            }
        } else if let Some((from, to)) = label.split_once("->") {
            Ok(Self::Substitute {
                from: from.to_owned(),
                to: to.to_owned(),
            })
        } else {
            Ok(Self::Literal(label.to_owned()))
        }
    }
}

#[derive(Clone, Debug, Eq)]
enum Number {
    Usize(usize),
    String(String),
    Both(usize, String),
}

impl Number {
    pub fn populate(&mut self) -> Result<(), String> {
        match self {
            &mut Self::Usize(n) => *self = Self::Both(n, n.to_string()),
            Self::String(s) => {
                let n = s.parse().map_err(|_| format!("{s:?} is not a number"))?;
                let s = std::mem::take(s);
                *self = Self::Both(n, s)
            }
            Self::Both(_, _) => {}
        }
        Ok(())
    }

    pub fn as_usize(&self) -> Option<usize> {
        match self {
            Self::String(_) => None,
            &Self::Usize(n) | &Self::Both(n, _) => Some(n),
        }
    }

    pub fn to_usize(&self) -> Result<usize, String> {
        if let Some(n) = self.as_usize() {
            Ok(n)
        } else {
            let mut this = self.clone();
            this.populate()?;
            // This call to `to_usize` should never enter this branch, so it will not cause a stack
            // overflow.
            this.to_usize()
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::Usize(_) => None,
            Self::String(s) | Self::Both(_, s) => Some(s),
        }
    }

    pub fn to_string(&self) -> Result<String, String> {
        if let Some(s) = self.as_string() {
            Ok(s.to_owned())
        } else {
            let mut this = self.clone();
            this.populate()?;
            // This call to `to_string` should never enter this branch, so it will not cause a stack
            // overflow.
            this.to_string()
        }
    }
}

impl Hash for Number {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_usize(self.to_usize().unwrap());
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Usize(this) | Self::Both(this, _),
                Self::Usize(other) | Self::Both(other, _),
            ) => this == other,
            (Self::String(this), Self::String(other))
            | (Self::String(this), Self::Both(_, other))
            | (Self::Both(_, this), Self::String(other)) => this == other,
            (Self::Usize(this), Self::String(other)) => this.to_string() == *other,
            (Self::String(this), Self::Usize(other)) => *this == other.to_string(),
        }
    }
}

fn part1(input: &mut dyn BufRead) -> io::Result<usize> {
    input
        .lines()
        .map(|line| {
            let buttons = line.and_then(|line| {
                line.split_ascii_whitespace()
                    .map(Button::from_str)
                    .map(|res| res.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)))
                    .collect::<io::Result<Vec<_>>>()
            })?;
            let mut new = HashSet::new();
            new.insert(Number::Usize(0));
            let mut history = new.clone();
            for _ in 0..3 {
                new = std::mem::take(&mut new)
                    .into_iter()
                    .flat_map(|n| buttons.iter().map(move |button| button.apply(&n)))
                    .filter(|n| !history.contains(n))
                    .collect();
                for n in &new {
                    let mut n = n.clone();
                    if let Err(e) = n.populate() {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, e));
                    }
                    history.insert(n);
                }
            }
            eprintln!(
                "Maximum number is {}",
                history.iter().map(|n| n.to_usize().unwrap()).max().unwrap()
            );
            Ok(history.iter().map(|n| n.to_usize().unwrap()).sum::<usize>())
        })
        .sum()
}

fn part2(input: &mut dyn BufRead) -> io::Result<usize> {
    input
        .lines()
        .map(|line| {
            let buttons = line.and_then(|line| {
                line.split_ascii_whitespace()
                    .map(Button::from_str)
                    .map(|res| res.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)))
                    .collect::<io::Result<Vec<_>>>()
            })?;
            let mut new = HashSet::new();
            new.insert(Number::Usize(0));
            let mut history = new.clone();
            while !new.is_empty() {
                new = std::mem::take(&mut new)
                    .into_iter()
                    .flat_map(|n| buttons.iter().map(move |button| button.apply(&n)))
                    .filter(|n| !history.contains(n))
                    .collect();
                for n in &new {
                    let mut n = n.clone();
                    if let Err(e) = n.populate() {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, e));
                    }
                    history.insert(n);
                }
            }
            Ok(history.iter().map(|n| n.to_usize().unwrap()).sum::<usize>())
        })
        .sum()
}

pub(super) fn run() -> io::Result<()> {
    {
        println!("Year 2026 Day 5 Part 1");
        println!(
            "{:?}",
            part1(&mut BufReader::new(File::open("2026_05.txt")?))?
        );
    }
    {
        println!("Year 2026 Day 5 Part 2");
        println!(
            "{:?}",
            part2(&mut BufReader::new(File::open("2026_05.txt")?))?
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    const TEST_DATA: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn test_part1() -> io::Result<()> {
        let expected = 4268;
        let actual = part1(&mut Cursor::new(TEST_DATA))?;
        assert_eq!(expected, actual);
        Ok(())
    }

    #[test]
    fn test_part2() -> io::Result<()> {
        let expected = 35_332_647;
        let actual = part2(&mut Cursor::new(TEST_DATA))?;
        assert_eq!(expected, actual);
        Ok(())
    }
}
