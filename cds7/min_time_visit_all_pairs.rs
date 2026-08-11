struct Solution;

impl Solution {
    pub fn min_time_to_visit_all_points(points: Vec<Vec<i32>>) -> i32 {
        let mut points = points.clone();
        points.sort_by(|x, y| x[0].cmp(&y[0]).then(x[1].cmp(&y[1])));
        println!("{:?}", points);
        let mut ans = 0;
        for i in 0..points.len() - 1 {
            let min_distance =
                (points[i + 1][0] - points[i][0]).min(points[i + 1][1] - points[i][1]);
            ans = ans + min_distance + points[i + 1][0] - points[i][0] + points[i + 1][1]
                - points[i][1]
        }
        ans
    }
}
fn main() {}
