struct Solution;

impl Solution {
    pub fn restore_ip_addresses(s: String) -> Vec<String> {
        fn rec(i: usize, s: &str, formation: &mut Vec<u8>, ans: &mut Vec<Vec<u8>>) {
            if i == s.len() {
                if formation.len() == 4 {
                    ans.push(formation.clone());
                }
                println!("{:?}", formation);
                return;
            }
            if i + 3 <= s.len()
                && let Ok(parsed) = s[i..i + 3].parse::<u8>()
                && &s[i..i + 1] != "0"
            {
                formation.push(parsed);
                rec(i + 3, s, formation, ans);
                formation.pop();
            }
            if i + 2 <= s.len()
                && let Ok(parsed) = s[i..i + 2].parse::<u8>()
                && &s[i..i + 1] != "0"
            {
                formation.push(parsed);
                rec(i + 2, s, formation, ans);
                formation.pop();
            }
            if i + 1 <= s.len()
                && let Ok(parsed) = s[i..i + 1].parse::<u8>()
            {
                formation.push(parsed);
                rec(i + 1, s, formation, ans);
                formation.pop();
            }
        }

        let mut ans = vec![];
        let mut formation = vec![];

        rec(0, &s, &mut formation, &mut ans);
        println!("{:?}", ans);
        ans.into_iter()
            .map(|itr| {
                itr.iter()
                    .map(|it| it.to_string())
                    .collect::<Vec<_>>()
                    .join(".")
            })
            .collect()
    }
}

fn main() {
    let s = "25525511135";
    Solution::restore_ip_addresses(s.into());
}
