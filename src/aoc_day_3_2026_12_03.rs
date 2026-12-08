// Naieve tactic is find each tree than search for others to see whether a square can be formed
// Then rule out those trees
// Loop until all is done

// This is a 2D map so it can be represented by a 2D matrix

fn parse(s: &str) -> Vec<Vec<bool>> {
  // TODO: Technically this should probably include checks for the data's validity but
  s.lines()
    .map(|line| {
      line
        .chars()
        .map(|ch| match ch {
          '#' => true,
          '.' => false,
          _ => unreachable!("Input should only contain '.',   '#', or linebreaks ('\\n')."),
        })
        .collect()
    })
    .collect()
}

pub fn count_squares(grid: Vec<Vec<bool>>) -> i32 {
  // If it finds a true: go to the right until the end or until it sees another "true" record as n
  // TODO: there might be multiple squares using one grid
  let mut total = 0;
  for (row, line) in grid.iter().enumerate() {
    for (col, cell) in line.iter().enumerate() {
      if cell == &true {
        for dist in col + 1..line.len() {
          if line[dist] == true && check_square(&grid, (row, col), dist - col) {
            total += 1
          }
        }
      }
    }
  }

  total
}

// TODO: Top right is redundant since confirming that existed is how the dist was found
/// Checks the top right, bottom right, and bottom left corner of a "square".
/// `start` is formated as (y, x).
fn check_square(grid: &Vec<Vec<bool>>, start: (usize, usize), dist: usize) -> bool {
  dbg!(start);
  dbg!(dist);

  // TODO: Need to do some kind of bounds check because otherwise it will overflow on lower rows
  if start.0 + dist >= grid.len() {
    return false;
  }

  grid[start.0][start.1 + dist] // top right
    && grid[start.0 + dist][start.1 + dist] // bottom right
    && grid[start.0 + dist][start.1] // bottom left
}

#[cfg(test)]
mod test {
  use crate::aoc_day_3_2026_12_03::{check_square, count_squares, parse};

  #[test]
  fn parse_converts_hashes_to_true_and_dots_to_false() {
    let t_1 = parse("#...#\n.....\n.....\n.....\n#...#");
    let expected_1 = [
      [true, false, false, false, true],
      [false, false, false, false, false],
      [false, false, false, false, false],
      [false, false, false, false, false],
      [true, false, false, false, true],
    ];
    assert_eq!(t_1, expected_1);

    let t_2 = parse(".#..#\n.....\n.....\n.#..#\n.....");
    let expected_2 = [
      [false, true, false, false, true],
      [false, false, false, false, false],
      [false, false, false, false, false],
      [false, true, false, false, true],
      [false, false, false, false, false],
    ];
    assert_eq!(t_2, expected_2);

    let t_3 = parse(".....\n.....\n.##..\n.##..\n.....");
    let expected_3 = [
      [false, false, false, false, false],
      [false, false, false, false, false],
      [false, true, true, false, false],
      [false, true, true, false, false],
      [false, false, false, false, false],
    ];
    assert_eq!(t_3, expected_3);

    let t_4 = parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#");
    let expected_4 = [
      [true, false, true, true, true],
      [false, true, true, false, true],
      [true, true, false, true, true],
      [false, true, false, true, false],
      [false, true, true, false, true],
    ];
    assert_eq!(t_4, expected_4);

    let t_5 = parse("#..#\n.##.\n.##.\n#..#");
    let expected_5 = [
      [true, false, false, true],
      [false, true, true, false],
      [false, true, true, false],
      [true, false, false, true],
    ];
    assert_eq!(t_5, expected_5);

    let t_6 = parse("#...#\n.....\n..#.#\n.....\n#.#.#");
    let expected_6 = [
      [true, false, false, false, true],
      [false, false, false, false, false],
      [false, false, true, false, true],
      [false, false, false, false, false],
      [true, false, true, false, true],
    ];
    assert_eq!(t_6, expected_6);

    let t_7 = parse("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#");
    let expected_7 = [
      [true, false, false, false, true, false, false],
      [false, false, false, false, false, false, false],
      [false, false, true, false, false, false, true],
      [false, false, false, false, false, false, false],
      [true, false, false, false, true, false, false],
      [false, false, false, false, false, false, false],
      [false, false, true, false, false, false, true],
    ];
    assert_eq!(t_7, expected_7);

    let t_8 = parse(".##..\n.##.#\n.....\n#.##.\n..##.");
    let expected_8 = [
      [false, true, true, false, false],
      [false, true, true, false, true],
      [false, false, false, false, false],
      [true, false, true, true, false],
      [false, false, true, true, false],
    ];
    assert_eq!(t_8, expected_8);

    let t_9 = parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#");
    let expected_9 = [
      [true, false, true, false, true],
      [false, false, false, false, false],
      [true, false, true, false, true],
      [false, false, false, false, false],
      [true, false, true, false, true],
    ];
    assert_eq!(t_9, expected_9);

    let t_10 = parse("#####\n#####\n#####\n#####\n#####");
    let expected_10 = [
      [true, true, true, true, true],
      [true, true, true, true, true],
      [true, true, true, true, true],
      [true, true, true, true, true],
      [true, true, true, true, true],
    ];
    assert_eq!(t_10, expected_10);
  }

  #[test]
  fn check_grid_1_square_case_1() {
    let t_1 = parse("#...#\n.....\n.....\n.....\n#...#");
    assert!(check_square(&t_1, (0, 0), 4));
  }

  #[test]
  fn check_grid_1_square_case_2() {
    let t_2 = parse(".#..#\n.....\n.....\n.#..#\n.....");
    assert!(check_square(&t_2, (0, 1), 3));
  }

  #[test]
  fn check_grid_1_square_case_3() {
    let t_3 = parse(".....\n.....\n.##..\n.##..\n.....");
    assert!(check_square(&t_3, (2, 1), 1));
  }

  #[test]
  fn check_grid_1_square_case_4() {
    let t_4 = parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#");
    assert!(check_square(&t_4, (1, 1), 3));
  }

  #[test]
  fn check_grid_2_square_case_1() {
    let t_5 = parse("#..#\n.##.\n.##.\n#..#");
    assert!(check_square(&t_5, (0, 0), 3));
    assert!(check_square(&t_5, (1, 1), 1));
  }

  #[test]
  fn check_grid_2_square_case_2() {
    let t_6 = parse("#...#\n.....\n..#.#\n.....\n#.#.#");
    assert!(check_square(&t_6, (0, 0), 4));
    assert!(check_square(&t_6, (2, 2), 2));
  }

  #[test]
  fn check_grid_2_square_case_3() {
    let t_7 = parse("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#");
    assert!(check_square(&t_7, (0, 0), 4));
    assert!(check_square(&t_7, (2, 2), 4));
  }

  #[test]
  fn check_grid_2_square_case_4() {
    let t_8 = parse(".##..\n.##.#\n.....\n#.##.\n..##.");
    assert!(check_square(&t_8, (0, 1), 1));
    assert!(check_square(&t_8, (3, 2), 1));
  }

  #[test]
  fn count_grid_1_square_case_1() {
    assert_eq!(count_squares(parse("#...#\n.....\n.....\n.....\n#...#")), 1);
  }

  #[test]
  fn count_grid_1_square_case_2() {}

  #[test]
  fn count_grid_1_square_case_3() {}

  #[test]
  fn count_grid_1_square_case_4() {}

  #[test]
  fn count_grid_2_square_case_1() {}

  #[test]
  fn count_grid_2_square_case_2() {}

  #[test]
  fn count_grid_2_square_case_3() {}

  #[test]
  fn count_grid_2_square_case_4() {}
}
