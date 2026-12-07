use advent_of_code_2026::read_input;
use anyhow::{Context, bail};
use petgraph::graphmap::UnGraphMap;

fn parse(input: &[String]) -> anyhow::Result<UnGraphMap<i32, ()>> {
    let mut graph = UnGraphMap::new();

    for line in input {
        let (node, neighbors) = line
            .split_once("-")
            .context("Wrong line format: missing dash")?;
        let neighbors = neighbors.split(",");

        let node_id = node.parse()?;

        for neighbor in neighbors {
            let neighbor_id = neighbor.parse()?;
            graph.add_edge(node_id, neighbor_id, ());
        }
    }

    Ok(graph)
}

fn map_to_grid(graph: &UnGraphMap<i32, ()>) -> Vec<Vec<i32>> {
    let width = graph.node_count().isqrt();
    assert!(width * width == graph.node_count());

    let mut grid = vec![vec![-1; width]; width];

    let corners: Vec<i32> = graph
        .nodes()
        .filter(|n| graph.neighbors(*n).count() == 2)
        .collect();
    assert!(corners.len() == 4);

    let corners_distance: Vec<_> = corners
        .iter()
        .map(|start| petgraph::algo::dijkstra(graph, *start, None, |_| 1))
        .collect();

    let corner1 = 0;
    // Find an orthogonal corner, not the diagonal
    let corner2 = if corners_distance[0][&corners[1]] == width - 1 {
        1
    } else {
        2
    };
    assert!(corners_distance[0][&corners[corner2]] == width - 1);

    for (node, dist1, dist2) in corners_distance[corner1]
        .iter()
        .map(|(node, dist1)| (node, dist1, corners_distance[corner2][node]))
    {
        let x = (dist1 + width - dist2 - 1) / 2;
        let y = (dist1 + dist2 + 1 - width) / 2;

        assert!(grid[y][x] == -1);
        grid[y][x] = *node;
    }

    grid
}

fn find_in_grid(grid: &[Vec<i32>], num: i32) -> anyhow::Result<(i32, i32)> {
    for (y, line) in grid.iter().enumerate() {
        for (x, val) in line.iter().enumerate() {
            if num == *val {
                return Ok((y.try_into()?, x.try_into()?));
            }
        }
    }

    bail!("Could not find {num} in grid!")
}

type TransformationFn = Box<dyn Fn(i32, i32) -> (i32, i32)>;

fn calc_transformation(grid: &[Vec<i32>]) -> anyhow::Result<TransformationFn> {
    let first = find_in_grid(grid, 1)?;
    let second = find_in_grid(grid, 2)?;
    let third = find_in_grid(grid, 3)?;

    let scale_x = (47 - 29) / (first.0 - second.0);
    let scale_y = (30 - 59) / (first.1 - second.1);

    let offset_x = 47 - first.0 * scale_x;
    let offset_y = 30 - first.1 * scale_y;

    fn transform(
        scale_x: i32,
        scale_y: i32,
        offset_x: i32,
        offset_y: i32,
        x: i32,
        y: i32,
    ) -> (i32, i32) {
        (x * scale_x + offset_x, y * scale_y + offset_y)
    }

    let third_transformed = transform(scale_x, scale_y, offset_x, offset_y, third.0, third.1);

    if !matches!(third_transformed, (56, 35)) {
        bail!("grid is flipped!");
    };

    Ok(Box::from(move |x, y| {
        transform(scale_x, scale_y, offset_x, offset_y, x, y)
    }))
}

fn main() -> anyhow::Result<()> {
    let input = read_input("day6")?;

    let graph = parse(&input)?;

    let grid = map_to_grid(&graph);
    let width = grid.len();

    println!("center = {}", grid[width / 2][width / 2]);

    let transform = calc_transformation(&grid)?;
    let id_year = find_in_grid(&grid, 2026)?;

    println!("2026 = {:?}", transform(id_year.0, id_year.1));

    Ok(())
}
