#include <algorithm>
#include <bits/stdc++.h>
#include <deque>
using namespace std;

typedef long long ll;
typedef pair<ll, ll> pll;
typedef vector<bool> vbl;
typedef vector<ll> vll;
typedef vector<vll> vvll;
typedef vector<string> vstr;
typedef vector<pll> vpll;

#define endl '\n'
#define all(x) x.begin(), x.end()
#define rall(x) x.rbegin(), x.rend()
constexpr ll mod = 1000000007;

inline void Parvez() {
    ios_base::sync_with_stdio(0);
    cin.tie(0);
    cout.tie(0);
}
template <class T> inline istream &operator>>(istream &in, vector<T> &v) {
    for (T &x : v) {
        in >> x;
    }
    return in;
}
template <class T> inline ostream &operator<<(ostream &out, vector<T> &v) {
    if (v.empty())
        return out;
    for (ll i = 0; i < v.size() - 1; i++) {
        out << v[i] << ' ';
    }
    out << v[v.size() - 1];
    return out;
}

void solution(ll &T) {
    ll n, x, y;
    cin >> n >> x >> y;
    vll v(n);
    cin >> v;
    auto mn = min_element(v.begin() + x, v.begin() + y);
    deque<ll> ans;
    deque<ll> outer;
    for (auto it = mn; it != v.begin() + y; it++) {
        // cout<<*it<<' ';
        ans.push_back(*it);
    }
    for (auto it = v.begin() + x; it != mn; it++) {
        // cout<<*it<<' ';
        ans.push_back(*it);
    }
    for (auto it = v.begin(); it != v.begin() + x; it++) {
        outer.push_back(*it);
    }
    for (auto it = v.begin() + y; it != v.end(); it++) {
        outer.push_back(*it);
    }

    deque<ll> final_ans;
    while (outer.size() and outer.front() < ans.front()) {
        final_ans.push_back(outer.front());
        outer.pop_front();
    }

    while (ans.size()) {
        final_ans.push_back(ans.front());
        ans.pop_front();
    }

    while (outer.size()) {
        final_ans.push_back(outer.front());
        outer.pop_front();
    }

    for (auto it : final_ans) {
        cout << it << " ";
    }
    cout << endl;
}

signed main() {
    Parvez();
    ll TT = 1;
    cin >> TT;
    for (ll T = 1; T <= TT; T++)
        solution(T);
    return 0;
}