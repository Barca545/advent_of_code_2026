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

fn count_squares(map: Vec<Vec<bool>>) {
  // If it finds a true: go to the right until the end or until it sees another "true" record as n
  let total = 0;
}

#[cfg(test)]
mod test {
  use crate::aoc_day_3_2026_12_03::parse;

  #[test]
  fn parse_works() {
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

    let t_6 = parse("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#");
    let expected_6 = [
      [true, false, false, false, true, false, false],
      [false, false, false, false, false, false, false],
      [false, false, true, false, false, false, true],
      [false, false, false, false, false, false, false],
      [true, false, false, false, true, false, false],
      [false, false, false, false, false, false, false],
      [false, false, true, false, false, false, true],
    ];
    assert_eq!(t_6, expected_6);

    let t_7 = parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#");
    let expected_7 = [
      [true, false, true, false, true],
      [false, false, false, false, false],
      [true, false, true, false, true],
      [false, false, false, false, false],
      [true, false, true, false, true],
    ];
    assert_eq!(t_7, expected_7);

    let t_8 = parse("#####\n#####\n#####\n#####\n#####");
    let expected_8 = [
      [true, true, true, true, true],
      [true, true, true, true, true],
      [true, true, true, true, true],
      [true, true, true, true, true],
      [true, true, true, true, true],
    ];
    assert_eq!(t_8, expected_8);
  }
}
