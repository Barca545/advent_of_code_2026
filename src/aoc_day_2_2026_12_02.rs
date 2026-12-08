use std::collections::HashMap;

const WAYPOINT_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[derive(Debug, PartialEq, Eq, Hash)]
struct NodeKey(usize, usize);

pub fn calc_travel_distance(prog: &str) -> u32 {
  // Starting at red--how far will the robot travel?
  let mut dist = 0;
  let mut curr_idx = 0;
  let mut paths = HashMap::new();

  for c in prog.chars() {
    // Find the idx of the point
    let new_idx = WAYPOINT_ORDER.iter().position(|el| *el == c).unwrap();
    if new_idx == curr_idx {
      dist += WAYPOINT_ORDER.len() as u32;
    } else if let Some(travel_dist) = paths.get(&NodeKey(curr_idx, new_idx)) {
      dist += travel_dist;
    } else {
      let travel_dist;

      if curr_idx >= new_idx {
        travel_dist = (WAYPOINT_ORDER.len() - curr_idx + new_idx) as u32;

        paths.insert(NodeKey(curr_idx, new_idx), travel_dist);
      } else {
        travel_dist = (new_idx - curr_idx) as u32;
        paths.insert(NodeKey(curr_idx, new_idx), travel_dist);
      }

      dist += travel_dist;
    }

    curr_idx = new_idx;
  }

  return dist;
}

pub fn create_max_travel(prog: &str) -> String {
  let mut map: HashMap<usize, usize> = HashMap::new();

  for c in prog.chars() {
    map
      .entry(WAYPOINT_ORDER.iter().position(|ch| c == *ch).unwrap())
      .and_modify(|freq| *freq += 1)
      .or_insert(1);
  }

  let mut out = String::with_capacity(prog.len());

  // The waypoint furthest away from a waypoint is either itself or the waypoint behind it

  // Start on red
  let mut i = 0;
  while !map.is_empty() {
    if let Some(freq) = map.remove(&i) {
      out.extend([WAYPOINT_ORDER[i]].repeat(freq))
    }
    i = i.checked_sub(1).unwrap_or(WAYPOINT_ORDER.len() - 1)
  }

  out
}

#[cfg(test)]
mod test {
  use crate::aoc_day_2_2026_12_02::{calc_travel_distance, create_max_travel, NodeKey};

  #[test]
  fn distance_test() {
    // Test values given from problem
    assert_eq!(calc_travel_distance("roygbv"), 11);
    assert_eq!(calc_travel_distance("vbgyor"), 30);
    assert_eq!(calc_travel_distance("vvvvvv"), 35);
    assert_eq!(calc_travel_distance("obbvb"), 16);
  }

  #[test]
  fn find_max_distance() {
    let rrbbyy = create_max_travel("rybryb");
    assert_eq!(calc_travel_distance(&rrbbyy), 32);
    assert_eq!(rrbbyy, "rrbbyy");

    let rvvvbg = create_max_travel("vrvbvg");
    assert_eq!(calc_travel_distance(&rvvvbg), 33);
    assert_eq!(rvvvbg, "rvvvbg");

    let rvgyyyoooo = create_max_travel("groovyyoyo");
    // assert_eq!(calc_travel_distance(&rvgyyyoooo), 55);
    assert_eq!(rvgyyyoooo, "rvgyyyoooo");

    let rrrvvvbbbyyyooo = create_max_travel("roygbvroygbvroygbv");
    assert_eq!(calc_travel_distance(&rrrvvvbbbyyyooo), 103);
    assert_eq!(rrrvvvbbbyyyooo, "rrrvvvbbbgggyyyooo");
  }
}
