use std::collections::HashMap;

use advent_of_code_2026::read_input;
use anyhow::bail;
use regex::regex;

#[derive(Debug)]
enum PosInstruction {
    Absolute(i32, i32),
    Relative(String, i32, i32),
    Between(String, String, i32, i32), // index, count
    After(String, String),
}

fn parse(input: &str) -> anyhow::Result<(String, PosInstruction)> {
    let absolute_regex = regex!(r"(?<name>.+) is at (?<x>\d+),(?<y>\d+)");
    let relative_regex = regex!(r"(?<name>.+) is \+?(?<x>-?\d+),\+?(?<y>-?\d+) from (?<other>.+)");
    let between_regex = regex!(r"(?<name>.+) is between (?<first>.+) and (?<second>.+)");

    if let Some(capture) = absolute_regex.captures(input) {
        return Ok((
            capture.name("name").unwrap().as_str().into(),
            PosInstruction::Absolute(
                capture.name("x").unwrap().as_str().parse()?,
                capture.name("y").unwrap().as_str().parse()?,
            ),
        ));
    } else if let Some(capture) = relative_regex.captures(input) {
        return Ok((
            capture.name("name").unwrap().as_str().into(),
            PosInstruction::Relative(
                capture.name("other").unwrap().as_str().into(),
                capture.name("x").unwrap().as_str().parse()?,
                capture.name("y").unwrap().as_str().parse()?,
            ),
        ));
    } else if let Some(capture) = between_regex.captures(input) {
        return Ok((
            capture.name("name").unwrap().as_str().into(),
            PosInstruction::Between(
                capture.name("first").unwrap().as_str().into(),
                capture.name("second").unwrap().as_str().into(),
                1,
                2,
            ),
        ));
    }

    bail!("String does not match!");
}

fn extend_instructions(
    instr: &[(String, PosInstruction)],
) -> anyhow::Result<HashMap<String, Vec<PosInstruction>>> {
    let mut instructions: HashMap<String, Vec<PosInstruction>> = HashMap::new();

    for instruction in instr {
        match &instruction.1 {
            PosInstruction::Absolute(x, y) => instructions
                .entry(instruction.0.clone())
                .or_default()
                .push(PosInstruction::Absolute(*x, *y)),
            PosInstruction::Relative(other, diff_x, diff_y) => {
                instructions
                    .entry(instruction.0.clone())
                    .or_default()
                    .push(PosInstruction::Relative(other.clone(), *diff_x, *diff_y));
                instructions
                    .entry(other.clone())
                    .or_default()
                    .push(PosInstruction::Relative(
                        instruction.0.clone(),
                        -diff_x,
                        -diff_y,
                    ));
            }
            PosInstruction::Between(first, second, 1, 2) => {
                instructions
                    .entry(instruction.0.clone())
                    .or_default()
                    .push(PosInstruction::Between(first.clone(), second.clone(), 1, 2));
                instructions
                    .entry(first.clone())
                    .or_default()
                    .push(PosInstruction::After(second.clone(), instruction.0.clone()));
                instructions
                    .entry(second.clone())
                    .or_default()
                    .push(PosInstruction::After(first.clone(), instruction.0.clone()));
            }
            PosInstruction::Between(_, _, _, _) => {
                bail!("Input cannot contain non-standard between instruction")
            }
            PosInstruction::After(_, _) => bail!("Input cannot contain after instruction"),
        }
    }

    Ok(instructions)
}

fn update_positions<'a>(
    instr: &'a HashMap<String, Vec<PosInstruction>>,
    positions: &mut HashMap<&'a str, (i32, i32)>,
) -> bool {
    let mut updated = false;

    for (name, instructions) in instr {
        if positions.contains_key(name.as_str()) {
            continue;
        }

        for instruction in instructions {
            match instruction {
                PosInstruction::Absolute(x, y) => {
                    positions.insert(name, (*x, *y));
                    updated = true;
                    break;
                }
                PosInstruction::Relative(other, diff_x, diff_y) => {
                    if let Some((other_x, other_y)) = positions.get(other.as_str()) {
                        positions.insert(name, (other_x + diff_x, other_y + diff_y));
                        updated = true;
                        break;
                    }
                }
                PosInstruction::Between(first, second, index, count) => {
                    if let Some((first_x, first_y)) = positions.get(first.as_str())
                        && let Some((second_x, second_y)) = positions.get(second.as_str())
                    {
                        positions.insert(
                            name,
                            (
                                (first_x + second_x) * index / count,
                                (first_y + second_y) * index / count,
                            ),
                        );
                        updated = true;
                        break;
                    }
                }
                PosInstruction::After(first, second) => {
                    if let Some((first_x, first_y)) = positions.get(first.as_str())
                        && let Some((second_x, second_y)) = positions.get(second.as_str())
                    {
                        positions.insert(
                            name,
                            (
                                (second_x - first_x) * 2 + first_x,
                                (second_y - first_y) * 2 + first_y,
                            ),
                        );
                        updated = true;
                        break;
                    }
                }
            }
        }
    }

    updated
}

fn main() -> anyhow::Result<()> {
    let parsed_input = read_input("day7")?
        .iter()
        .map(|s| parse(s))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let instructions = extend_instructions(&parsed_input)?;

    let mut positions = HashMap::new();
    while update_positions(&instructions, &mut positions) {}

    dbg!(&positions, &instructions);

    println!(
        "shovel = {:?}, x = {:?}",
        positions.get("SHOVEL"),
        positions.get("X")
    );

    Ok(())
}
