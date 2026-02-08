use core::num;

struct Solution;
impl Solution {
    pub fn minimum_cost(nums: Vec<i32>) -> i32 {
        let mut x = nums[1..];
        x.sort_unstable();

        nums[0] + x[0] + x[1]
    }
}

fn main() {}
