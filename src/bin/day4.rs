use advent_of_code_2026::read_input;

fn has_repetition(input: &str, n: usize) -> Option<String> {
    let mut vec: Vec<Option<char>> = vec![None; n];

    for (idx, ch) in input.chars().enumerate() {
        if ch == '?' {
            continue;
        }

        match vec[idx % n] {
            None => vec[idx % n] = Some(ch),
            Some(other) if ch != other => return None,
            _ => {}
        }
    }

    Some(vec.iter().map(|opt| opt.unwrap_or('r')).collect())
}

fn find_repetition(input: &str) -> String {
    (1..=input.chars().count())
        .filter_map(|n| has_repetition(input, n))
        .next()
        .expect("There should be at least one repetition at n == char_count")
}

fn main() -> anyhow::Result<()> {
    let input = read_input("day4")?;

    let len: usize = input
        .iter()
        .map(|str| find_repetition(str).chars().count())
        .sum();

    let combined_len = find_repetition(&input.concat()).chars().count();

    println!("Hello world! instructions = {len}, single instruction = {combined_len}");

    Ok(())
}
