#![allow(unused)]

fn solve(sc: &mut Scanner, case: usize) {
    let mut n: i64 = sc.next();
    let mut k: i64 = sc.next();
    if k * (k - 1) / 2 + 1 < n {
        (-1).println();
        return;
    }
    let (mut l, mut r, mut m) = (0, k, 0);
    while l <= r {
        m = l + (r - l) / 2;
        let cal = k * (k - 1) / 2 + 1 - m * (m + 1) / 2;
        if cal < n {
            r = m - 1;
        } else {
            l = m + 1;
        }
        // m.println();
    }
    (k - r - 1).println();
}

fn main() {
    let mut sc = Scanner::new();
    let t: usize = 1;
    // let t: usize = sc.next();
    (1..=t).for_each(|case| solve(&mut sc, case));
}
trait Print {
    fn println(&self);
}
impl<T: std::fmt::Display> Print for T {
    fn println(&self) {
        println!("{}", self);
    }
}

trait Prints {
    fn println(&self);
}
impl<T: std::fmt::Display> Prints for Vec<T> {
    fn println(&self) {
        if let Some((last, elements)) = self.split_last() {
            for element in elements {
                print!("{} ", element);
            }
            println!("{}", last);
        }
    }
}
struct Scanner {
    arr: Vec<String>,
}
impl Scanner {
    fn new() -> Self {
        Self { arr: Vec::new() }
    }
    fn next<T: std::str::FromStr>(&mut self) -> T
    where
        T::Err: std::fmt::Debug,
    {
        if self.arr.is_empty() {
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            self.arr = input.split_whitespace().rev().map(String::from).collect();
        }
        self.arr.pop().unwrap().parse().unwrap()
    }

    fn vec<T: std::str::FromStr>(&mut self, n: usize) -> Vec<T>
    where
        T::Err: std::fmt::Debug,
    {
        (0..n).map(|_| self.next()).collect()
    }
}
