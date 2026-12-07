use std::{
    collections::{HashSet, VecDeque},
    println,
};

use advent_of_code_2026::read_input;
use anyhow::Context;
use regex::regex;

#[derive(Debug)]
enum Button {
    Add(u64),
    Mult(u64),
    Div(u64),
    Repl(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, input: u64) -> u64 {
        match self {
            Button::Add(digit) => input * 10 + digit,
            Button::Mult(mult) => input * mult,
            Button::Div(div) => input / div,
            Button::Repl(from, to) => input
                .to_string()
                .replace(from, to)
                .parse()
                .expect("Replacing digits with other digits shouldn't fail"),
            Button::Oct => format!("{input:o}")
                .parse()
                .expect("Octal strings only contain digits"),
            Button::Bksp => input / 10,
        }
    }
}

fn parse(input: &str) -> anyhow::Result<Vec<Button>> {
    let button_regex = regex!(
        r"\[(?:(?<add>\d)|\*(?<mult>\d)|\/(?<div>\d)|(?<repla>\d)->(?<replb>\d)|(?<oct>oct)|(?<bksp>bksp))\]"
    );

    let mut buttons = vec![];

    for capture in button_regex.captures_iter(input) {
        if let Some(digit) = capture.name("add") {
            buttons.push(Button::Add(digit.as_str().parse()?));
        } else if let Some(digit) = capture.name("mult") {
            buttons.push(Button::Mult(digit.as_str().parse()?));
        } else if let Some(digit) = capture.name("div") {
            buttons.push(Button::Div(digit.as_str().parse()?));
        } else if let Some(digit1) = capture.name("repla")
            && let Some(digit2) = capture.name("replb")
        {
            buttons.push(Button::Repl(digit1.as_str().into(), digit2.as_str().into()));
        } else if capture.name("oct").is_some() {
            buttons.push(Button::Oct);
        } else if capture.name("bksp").is_some() {
            buttons.push(Button::Bksp);
        }
    }

    Ok(buttons)
}

fn part1(buttons: &[Button]) -> HashSet<u64> {
    let mut set = HashSet::new();
    set.insert(0u64);

    for _i in 0..3 {
        let before = Vec::from_iter(set.iter().copied());
        for num in before {
            for button in buttons.iter() {
                set.insert(button.apply(num));
            }
        }
    }

    set
}

fn part2(buttons: &[Button]) -> Vec<u64> {
    let mut found = [false; 10000];
    let mut queue = VecDeque::new();
    found[0] = true;
    queue.push_back(0u64);

    while let Some(num) = queue.pop_front() {
        for button in buttons.iter() {
            let applied = button.apply(num);
            if applied < 10000 && !found[applied as usize] {
                found[applied as usize] = true;
                queue.push_back(applied);
            }
        }
    }

    found
        .iter()
        .enumerate()
        .filter_map(|(num, found)| found.then_some(num as u64))
        .collect()
}

fn main() -> anyhow::Result<()> {
    let input = read_input("day5")?;

    let buttons = parse(input.first().context("Empty input")?)?;

    println!(
        "part1 sum = {}",
        part1(&buttons).iter().copied().sum::<u64>()
    );
    println!(
        "part2 sum = {}",
        part2(&buttons).iter().copied().sum::<u64>()
    );

    Ok(())
}
