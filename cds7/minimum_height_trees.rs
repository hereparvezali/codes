use std::collections::{BTreeMap, HashSet};

struct Solution;
impl Solution {
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        if n==1 {
            return vec![0];
        }
        let mut mp: BTreeMap<i32, HashSet<i32>> = BTreeMap::new();
        for v in edges {
            let (a, b) = (v[0], v[1]);
            let vcb = vec![b].into_iter().collect();
            mp.entry(a).or_insert(vcb).insert(b);
            let vca = vec![a].into_iter().collect();
            mp.entry(b).or_insert(vca).insert(a);
        }

        while mp.len()>2 {
            let mut keys = vec![];
            for (k, v) in mp.iter() {
                if v.len()==1 {
                    keys.push((*k, *v.iter().nth(0).unwrap()));
                }
            }
            for (k, v)  in keys {
                mp.remove(&k);
                mp.entry(v).or_default().remove(&k);
            }
        }

        mp.keys().cloned().collect()
    }
}

fn main() {
    println!(
        "{:?}",
        Solution::find_min_height_trees(
            6,
            vec![vec![3, 0], vec![3, 1], vec![3, 2], vec![3, 4], vec![5, 4]]
        )
    )
}
