#include <bits/stdc++.h>
#include <climits>
#include <vector>
using namespace std;
template <class T> inline istream &operator>>(istream &in, vector<T> &v) {
    for (T &x : v) {
        in >> x;
    }
    return in;
}

class Solution {
  public:
    int findShortestCycle(int n, vector<vector<int>> &edges) {
        vector<vector<int>> v(n);
        for (auto x : edges) {
            v[x[0]].push_back(x[1]);
            v[x[1]].push_back(x[0]);
        }
        vector<int> vs(n, -1);
        int ans = INT_MAX;
        for(int i=0; i<n; i++){
            dfs(i, vs, v, ans, -1, 0);
        }
        return ans==INT_MAX? -1: ans;
    }
    void dfs(int s, vector<int> &vs, vector<vector<int>> &v, int &ans, int p,
             int depth = 0) {
        // cout << s << endl;
        if (vs[s] != -1) {
            if (depth >= vs[s]) {
                ans = min(ans, depth - vs[s]);
            }
            return;
        }
        vs[s] = depth;

        for (auto &c : v[s]) {
            if (c == p) {
                continue;
            }
            dfs(c, vs, v, ans, s, depth + 1);
        }
    }
};
signed main() {
    vector<vector<int>> v = {{1, 3}, {3, 5}, {5, 1}};
    Solution s;
    cout << s.findShortestCycle(6, v) << endl;
    return 0;
}