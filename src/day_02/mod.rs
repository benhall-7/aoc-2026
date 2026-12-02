use crate::Solution;

#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord)]
enum Instruction {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Instruction {
    fn from_char(c: char) -> Result<Self, char> {
        match c {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => Err(c),
        }
    }

    fn value(self) -> i32 {
        match self {
            Self::R => 0,
            Self::O => 1,
            Self::Y => 2,
            Self::G => 3,
            Self::B => 4,
            Self::V => 5,
        }
    }

    const fn cycle_length() -> i32 {
        6
    }
}

fn get_instructions() -> Vec<Instruction> {
    let input = include_str!("input.txt");
    input
        .lines()
        .nth(0)
        .unwrap()
        .chars()
        .map(|c| Instruction::from_char(c))
        .collect::<Result<Vec<Instruction>, char>>()
        .unwrap()
}

pub struct Day2;

fn step_distance(current: Instruction, next: Instruction) -> i32 {
    let current_value = current.value();
    let next_value = next.value();
    let val = (next_value - (current_value + 1)).rem_euclid(Instruction::cycle_length()) + 1;
    val
}

impl Solution for Day2 {
    fn problem1(&mut self) {
        let instructions = get_instructions();
        let init = (Instruction::R, 0); // initial instruction and distance
        let end = instructions.iter().fold(init, |mut state, instr| {
            state.1 += step_distance(state.0, *instr);
            state.0 = *instr;
            state
        });
        println!("{:?}", end.1)
    }

    fn problem2(&mut self) {
        let mut instructions = get_instructions();
        instructions
            .sort_by_key(|instr| -(instr.value() - 1).rem_euclid(Instruction::cycle_length()));
        let init = (Instruction::R, 0); // initial instruction and distance
        let end = instructions.iter().fold(init, |mut state, instr| {
            state.1 += step_distance(state.0, *instr);
            state.0 = *instr;
            state
        });
        println!("{:?}", end.1)
    }
}
