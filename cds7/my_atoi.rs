struct Solution;
impl Solution {
    pub fn my_atoi(s: String) -> i32 {
        match s
            .trim()
            .trim_start_matches("+")
            .trim_start_matches("0")
            .parse()
        {
            Ok(n) => n,
            Err(e) => match e.kind() {
                std::num::IntErrorKind::Empty => 0,
                std::num::IntErrorKind::InvalidDigit => 0,
                std::num::IntErrorKind::PosOverflow => i32::MAX,
                std::num::IntErrorKind::NegOverflow => i32::MIN,
                std::num::IntErrorKind::Zero => 0,
                _ => 0,
            },
        }
    }
}

fn main() {
    Solution::my_atoi(" -042".into());
    Solution::my_atoi("   -042".into());
    Solution::my_atoi("   -042".into());
}
