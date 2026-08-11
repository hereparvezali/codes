struct Solution;
impl Solution {
    pub fn maximize_square_hole_area(n: i32, m: i32, h_bars: Vec<i32>, v_bars: Vec<i32>) -> i32 {
        [h_bars, v_bars]
            .iter_mut()
            .filter_map(|mut bars| {
                bars.sort_unstable();
                bars.chunk_by(|a, b| b - a == 1)
                    .map(|c| c.len() as i32 + 1)
                    .max()
            })
            .min()
            .unwrap()
            .pow(2)
    }
}

fn main() {}
