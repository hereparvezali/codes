struct Solution;

impl Solution {
    pub fn reverse_words(s: String) -> String {
        s.trim()
            .split_whitespace()
            .rev()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn main() {
    println!("{}", Solution::reverse_words("  hello world  ".into()));
    Solution::reverse_words("a good   example".into());
}
