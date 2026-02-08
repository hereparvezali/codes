impl Solution {
    pub fn minimum_difference(mut nums: Vec<i32>, k: i32) -> i32 {
        nums.sort();
        nums.windows(k as usize)
            .map(|w| w.last().unwrap() - w.first().unwrap())
            .max()
            .unwrap()
    }
}
