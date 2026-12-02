use advent_of_code_2026::read_input;

fn main() -> anyhow::Result<()> {
    let input = read_input("day2")?;

    let program = input.into_iter().next().expect("Input file should contain a single line");


    let (last_wp, final_dist) = program.chars().fold((0, 0), |(wp, distance), next| {
        let index = match next {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unexpected character {next:?}"),
        };

        let step = (index - wp + 6 - 1) % 6 + 1;

        (index, distance + step)
    });

    println!("last_wp = {last_wp}, final_dist = {final_dist}");

    let (r, o, y, g, b, v) = program.chars().fold((0, 0, 0, 0, 0, 0), |(r, o, y, g, b, v), next| {
        match next {
            'r' => (r + 1, o, y, g, b, v),
            'o' => (r, o + 1, y, g, b, v),
            'y' => (r, o, y + 1, g, b, v),
            'g' => (r, o, y, g + 1, b, v),
            'b' => (r, o, y, g, b + 1, v),
            'v' => (r, o, y, g, b, v + 1),
            _ => panic!("Unexpected character {next:?}"),
        }
    });

    println!("r = {r}, o = {o}, y = {y}, g = {g}, b = {b}, v = {v}");

    let mut max_dist = (r + o + y + g + b + v) * 6 - 5;

    println!("max_dist = {max_dist}");

    Ok(())
}