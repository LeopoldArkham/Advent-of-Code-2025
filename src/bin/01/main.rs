use std::error::Error;
use std::iter::repeat_n;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    println!("{}", part1()?);
    println!("{}", part2()?);
    Ok(())
}

fn part1() -> Result<usize> {
    let instructions = parse_instructions(include_str!("input.txt"))?;
    Ok(count_0_landings(instructions))
}

fn part2() -> Result<usize> {
    let instructions = parse_instructions(include_str!("input.txt"))?;
    let instructions = instructions.iter().flat_map(Instruction::unroll);
    Ok(count_0_landings(instructions))
}

fn count_0_landings<I: IntoIterator<Item = Instruction>>(instructions: I) -> usize {
    instructions
        .into_iter()
        .scan(Dial::new(), |dial, current| {
            *dial = dial.turn(&current);
            Some(*dial)
        })
        .filter(|dial| dial.is_zero())
        .count()
}

#[derive(Debug, Clone)]
enum Instruction {
    Left(i32),
    Right(i32),
}

impl Instruction {
    fn unroll(&self) -> impl Iterator<Item = Instruction> {
        let (element, count) = match self {
            Instruction::Left(amount) => (Instruction::Left(1), *amount),
            Instruction::Right(amount) => (Instruction::Right(1), *amount),
        };

        repeat_n(element, count as usize)
    }
}
use std::str::FromStr;
impl FromStr for Instruction {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (dir, value) = s.split_at(1);

        let value = value.parse()?;

        match dir {
            "L" => Ok(Instruction::Left(value)),
            "R" => Ok(Instruction::Right(value)),
            _ => Err("Invalid direction".into()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Dial(u8);

impl Dial {
    const MODULO: i32 = 100;

    fn new() -> Self {
        Dial(50)
    }

    fn is_zero(&self) -> bool {
        self.0 == 0
    }

    fn turn(&self, instruction: &Instruction) -> Self {
        let delta = match instruction {
            Instruction::Left(v) => -v,
            Instruction::Right(v) => *v,
        };

        let next = (self.0 as i32 + delta).rem_euclid(Self::MODULO) as u8;
        Self(next)
    }
}

fn parse_instructions(input: &str) -> Result<Vec<Instruction>> {
    input
        .lines()
        .map(|ins| Instruction::from_str(ins))
        .collect()
}
