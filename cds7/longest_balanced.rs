struct Solution;

use std::collections::{HashMap, HashSet};
impl Solution {
    pub fn longest_balanced(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut st = HashSet::new();
        let mut precomp = vec![0; n];
        for i in 0..n {
            if i > 0 {
                precomp[i] += precomp[i - 1];
            }
            if st.contains(&nums[i]) == false {
                precomp[i] += if nums[i] % 2 == 0 { 1 } else { -1 };
                st.insert(nums[i]);
            }
        }
        precomp.insert(0, 0);
        println!("{:?}", precomp);
        let (mut i, mut j ) = (0, precomp.len()-1);
        while i<j {
            if precomp[i] !=0 {
                i+=1;
            }else if precomp[j]!=0 {
                j-=1;
            }else {
                return (j-i) as i32;
            }
        }
        0
    }
}

fn main() {
    Solution::longest_balanced(vec![2, 5, 4, 3]);
    Solution::longest_balanced(vec![3, 2, 2, 5, 4]);
    Solution::longest_balanced(vec![1,2, 3,2]);
}
