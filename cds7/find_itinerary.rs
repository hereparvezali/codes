use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

struct Solution;

impl Solution {
    pub fn find_itinerary(tickets: Vec<Vec<String>>) -> Vec<String> {
        let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for v in tickets.iter() {
            adj.entry(v[0].clone()).or_default().insert(v[1].clone());
        }

        let mut routes: Vec<Vec<String>> = Vec::with_capacity(100);
        let mut route: Vec<String> = Vec::with_capacity(100);
        let mut vs = HashSet::new();

        fn dfs(
            adj: &BTreeMap<String, BTreeSet<String>>,
            s: &str,
            route: &mut Vec<String>,
            routes: &mut Vec<Vec<String>>,
            vs: &mut HashSet<(String, String)>,
            depth: i32,
        ) {
            let parent = route.last().cloned().unwrap_or_default();
            if vs.contains(&(parent.clone(), s.to_string())) {
                return;
            }
            vs.insert((parent.clone(), s.to_string()));
            route.push(s.to_string());

            if depth == 0 {
                routes.push(route.clone());
            }
            if adj.contains_key(s) {
                for x in adj.get(s).unwrap() {
                    dfs(adj, x, route, routes, vs, depth - 1);
                }
            }
            // vs.remove(&(parent.clone(), s.to_string()));
            // route.pop();
        }
        dfs(
            &adj,
            "JFK",
            &mut route,
            &mut routes,
            &mut vs,
            tickets.len() as i32,
        );
        // println!("{:#?}", routes);
        routes.first().unwrap().clone()
    }
}
fn main() {
    let v = vec![
        vec!["JFK".to_string(), "SFO".to_string()],
        vec!["JFK".to_string(), "ATL".to_string()],
        vec!["SFO".to_string(), "ATL".to_string()],
        vec!["ATL".to_string(), "JFK".to_string()],
        vec!["ATL".to_string(), "SFO".to_string()],
    ];
    Solution::find_itinerary(v);
}
