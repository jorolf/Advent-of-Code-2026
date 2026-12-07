use advent_of_code_2026::read_input;

#[derive(Debug)]
struct Grid {
    width: usize,
    height: usize,
    data: Vec<bool>,
}

impl From<Vec<String>> for Grid {
    fn from(lines: Vec<String>) -> Self {
        let height = lines.len();
        let width = lines.first().map(|line| line.len()).unwrap_or(0);
        let data = lines
            .iter()
            .flat_map(|line| line.chars().map(|c| c == '#'))
            .collect();

        Grid {
            width,
            height,
            data,
        }
    }
}

impl Grid {
    #[inline]
    fn get(&self, x: usize, y: usize) -> bool {
        self.data[x + self.width * y]
    }

    fn count_grid_squares(&self, x: usize, y: usize) -> usize {
        if !self.get(x, y) {
            return 0;
        }

        let max_size = usize::min(self.width - x, self.height - y);

        let mut found = 0;

        for size in 1..max_size {
            if self.get(x + size, y) && self.get(x, y + size) && self.get(x + size, y + size) {
                found += 1;
            }
        }

        found
    }

    fn count_squares(&self, x: usize, y: usize) -> usize {
        let max_size = usize::min(self.width - x, self.height - y);

        let mut found = 0;

        for size in 1..max_size {
            for rotation in 0..size {
                if self.get(x + rotation, y)
                    && self.get(x + size, y + rotation)
                    && self.get(x + size - rotation, y + size)
                    && self.get(x, y + size - rotation)
                {
                    found += 1;
                }
            }
        }

        found
    }

    fn count_all_grid_squares(&self) -> usize {
        let mut sum = 0;

        for y in 0..self.height {
            for x in 0..self.width {
                sum += self.count_grid_squares(x, y)
            }
        }

        sum
    }

    fn count_all_squares(&self) -> usize {
        let mut sum = 0;

        for y in 0..self.height {
            for x in 0..self.width {
                sum += self.count_squares(x, y)
            }
        }

        sum
    }
}

fn main() -> anyhow::Result<()> {
    let input: Grid = read_input("day3")?.into();

    println!(
        "Grid squares = {}, all squares = {}",
        input.count_all_grid_squares(),
        input.count_all_squares()
    );

    Ok(())
}
