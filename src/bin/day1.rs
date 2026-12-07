use advent_of_code_2026::read_input;

fn main() -> anyhow::Result<()> {
    let input = read_input("day1")?;

    let input: Vec<usize> = input
        .iter()
        .map(|s| s.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;

    let mut occurrences = [0; 1000];

    for line in input {
        occurrences[line] += 1;
    }

    let mut pairs: Vec<_> = occurrences.iter().enumerate().collect();
    pairs.sort_by_key(|tpl| tpl.1);

    let [first, second, third] = pairs.last_chunk().expect("Array is larger than 3");
    println!(
        "first = {first:?}, second = {second:?}, third = {third:?}, multiplied = {}",
        first.0 * second.0 * third.0
    );

    let [last1, last2, last3] = pairs
        .iter()
        .skip_while(|tpl| tpl.1 == &0)
        .take(3)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    println!(
        "last1 = {last1:?}, last2 = {last2:?}, last3 = {last3:?}, multiplied = {}",
        last1.0 * last2.0 * last3.0
    );

    Ok(())
}
