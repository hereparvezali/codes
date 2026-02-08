struct Solution;
impl Solution {
    pub fn equal_substring(s: String, t: String, max_cost: i32) -> i32 {
        let bytes_s = s.as_bytes();
        let bytes_t = t.as_bytes();

        let mut l = 0;
        let mut cost = 0;
        let mut ans = 0;

        for r in 0..bytes_s.len() {
            cost += bytes_s[r].abs_diff(bytes_t[r]) as i32;

            while cost > max_cost {
                cost -= bytes_s[l].abs_diff(bytes_t[l]) as i32;
                l += 1;
            }

            ans = ans.max((r - l + 1) as i32);
        }

        ans
    }
}

fn main() {}
