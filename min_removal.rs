struct Solution;
impl Solution {
    pub fn min_removal(nums: Vec<i32>, k: i32) -> i32 {
        let (mn, mx) = nums
            .iter()
            .fold((i32::MAX, i32::MIN), |(mn, mx), y| (mn.min(*y), mx.max(*y)));
        let x = nums.iter().fold((0, 0), |(x, y), z| {
            (
                if *z > mn * k { x + 1 } else { x },
                if mx > *z * k { y + 1 } else { y },
            )
        });
        println!("{:?}", x);
        x.0.min(x.1)
    }
}

fn main() {
    Solution::min_removal(
        [32, 607, 740, 134, 944, 91, 410, 155, 493, 89, 12].into(),
        10,
    );
}
