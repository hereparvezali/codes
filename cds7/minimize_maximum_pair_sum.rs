use std::collections::VecDeque;
impl Solution {
    pub fn min_pair_sum(mut nums: Vec<i32>) -> i32 {
        nums.sort();
        let mut v: VecDeque<i32> = nums.iter().map(|&x| x).collect();
        let mut ans = Vec::with_capacity(nums.len());
        while v.len() > 1 {
            ans.push(*v.back().unwrap());
            ans.push(*v.front().unwrap());
            v.pop_back();
            v.pop_front();
        }
        if v.len() > 0 {
            ans.push(v[0]);
        }
        ans.windows(2).map(|w| w[0] + w[1]).max().unwrap()
    }
}
