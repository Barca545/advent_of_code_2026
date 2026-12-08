use std::collections::HashMap;

pub fn to_list(s: &str) -> Vec<u32> {
  s.trim()
    .split_ascii_whitespace()
    .map(|i| i.parse().unwrap())
    .collect()
}

pub fn find_most_common(a: Vec<u32>) -> [u32; 3] {
  if 3 > a.len() {
    panic!("Expected array longer than 3.")
  }

  let mut map: HashMap<u32, u32> = HashMap::new();

  for num in a {
    map.entry(num).and_modify(|freq| *freq += 1).or_insert(1);
  }

  let mut map_iter = map.into_iter();
  let mut res: [(u32, u32); 3] = [
    map_iter.next().unwrap(),
    map_iter.next().unwrap(),
    map_iter.next().unwrap(),
  ];

  // Sort large -> small because otherwise it may replace b in [a, b, c] when b > c
  // Use the number value as a tie breaker in case two numbers have the same frequency
  res.sort_unstable_by(|el, el1| el1.1.cmp(&el.1));

  'outer: for (k, v) in map_iter {
    for i in 0..3 {
      if v > res[i].1 {
        // Shift current values down
        if i < 2 {
          // General form would be i..res.len - 2
          // let end = res.len() - 2;
          res.copy_within(i..2, i + 1);
        }

        // Replace current value
        (res[i].0, res[i].1) = (k, v);

        continue 'outer;
      }
    }
  }

  res.map(|v| v.0)
}

#[cfg(test)]
mod test {
  use crate::aoc_day_1_2026_12_01::{find_most_common, to_list};

  const LIST: &'static str =
    "3 15 19 19 20 15 15 15 15 15 15 17 17 17 17 16 16 16 16 16 16 1 1 2 2 2 2 3 3 4 5 6 6 6 7 7 7 7 8 9 9 9 17 6 15 44 16";
  #[test]
  fn split_list() {
    assert_eq!(
      to_list(LIST),
      [
        3, 15, 19, 19, 20, 15, 15, 15, 15, 15, 15, 17, 17, 17, 17, 16, 16, 16, 16, 16, 16, 1, 1, 2,
        2, 2, 2, 3, 3, 4, 5, 6, 6, 6, 7, 7, 7, 7, 8, 9, 9, 9, 17, 6, 15, 44, 16
      ]
    )
  }

  #[test]
  fn find_common() {
    // 15 is at 7
    // 17 is at 5
    // 16 is at 6

    let out = find_most_common(to_list(LIST));

    assert!(out.contains(&15));
    assert!(out.contains(&16));
    assert!(out.contains(&17));
  }
}
