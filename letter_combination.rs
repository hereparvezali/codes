struct Solution;

impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        fn rec(i: usize, digits: &str, route: &mut Vec<char>, ans: &mut Vec<Vec<char>>) {
            if i == digits.len() {
                ans.push(route.clone());
                return;
            }
            match &digits[i..i + 1] {
                "2" => {
                    route.push('a');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('b');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('c');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "3" => {
                    route.push('d');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('e');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('f');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "4" => {
                    route.push('g');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('h');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('i');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "5" => {
                    route.push('j');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('k');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('l');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "6" => {
                    route.push('m');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('n');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('o');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "7" => {
                    route.push('p');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('q');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('r');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('s');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "8" => {
                    route.push('t');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('u');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('v');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                "9" => {
                    route.push('w');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('x');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('y');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                    route.push('z');
                    rec(i + 1, digits, route, ans);
                    route.pop();
                }
                _ => (),
            }
        }
        let (mut route, mut ans) = (Vec::new(), Vec::new());
        rec(0, &digits, &mut route, &mut ans);
        ans.into_iter().map(|x| x.into_iter().collect()).collect()
    }
}
fn main() {}
