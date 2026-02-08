struct Solution;
impl Solution {
    pub fn find_min_difference(time_points: Vec<String>) -> i32 {
        let mut times = time_points
            .iter()
            .map(|s| {
                let t = s
                    .split(":")
                    .map(|t| t.parse::<i32>().unwrap())
                    .collect::<Vec<_>>();
                t[0] * 60 + t[1]
            })
            .collect::<Vec<i32>>();
        times.sort();
        let ans = times.windows(2).map(|x| (x[1] - x[0]).abs()).min().unwrap();
        ans.min(1440 + *times.iter().min().unwrap() - *times.iter().max().unwrap())
    }
}
fn main() {
    let tms = vec!["23:59".to_string(), "00:00".to_string()];
    println!("{}", Solution::find_min_difference(tms));
}
