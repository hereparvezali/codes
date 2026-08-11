#include <bits/stdc++.h>
using namespace std;

typedef long long ll;
typedef pair<ll, ll> pll;
typedef vector<bool> vbl;
typedef vector<ll> vll;
typedef vector<vll> vvll;
typedef vector<string> vstr;
typedef vector<pll> vpll;

#define endl '\n'
#define all(x) x.begin(),x.end()
#define rall(x) x.rbegin(),x.rend()
constexpr ll mod = 1000000007;

inline void Parvez() { ios_base::sync_with_stdio(0);cin.tie(0);cout.tie(0); }
template<class T>inline istream& operator>>(istream& in, vector<T>& v) { for (T& x : v) { in >> x; }return in; }template<class T>inline ostream& operator<<(ostream& out, vector<T>& v) { if (v.empty()) return out;for (ll i = 0;i < v.size() - 1;i++) { out << v[i] << ' '; }out << v[v.size() - 1];return out; }

pair<ll, ll> converter(string s) {
    return { 8 - (s[1] - '0'), s[0] - 97 };
}
ll counter = 0;

vector<string> bfs(pair<ll, ll> src, pair<ll, ll> target) {
    queue<pair<ll, ll>> q;
    vector<vector<bool>> vs(8, vector<bool>(8, false));
    vector<vector<pair<ll, ll>>> fathers(8, vector<pair<ll, ll>>(8));

    q.push(src);
    vs[src.first][src.second] = true;

    while (q.size()) {
        if (q.front() == target) {
            break;
        }
        ll f = q.front().first;
        ll s = q.front().second;

        q.pop();

        if (f - 1 >= 0 and vs[f - 1][s] == false) {
            q.push({ f - 1, s });
            vs[f - 1][s] = true;
            fathers[f - 1][s] = { f, s };
        }
        if (s - 1 >= 0 and vs[f][s - 1] == false) {
            q.push({ f, s - 1 });
            vs[f][s - 1] = true;
            fathers[f][s - 1] = { f, s };
        }
        if (f + 1 < 8 and vs[f + 1][s] == false) {
            q.push({ f + 1, s });
            vs[f + 1][s] = true;
            fathers[f + 1][s] = { f, s };
        }
        if (s + 1 < 8 and vs[f][s + 1] == false) {
            q.push({ f, s + 1 });
            vs[f][s + 1] = true;
            fathers[f][s + 1] = { f, s };
        }

        if (f - 1 >= 0 and s - 1 >= 0 and vs[f - 1][s - 1] == false) {
            q.push({ f - 1, s - 1 });
            vs[f - 1][s - 1] = true;
            fathers[f - 1][s - 1] = { f, s };
        }
        if (f + 1 < 8 and s - 1 >= 0 and vs[f + 1][s - 1] == false) {
            q.push({ f + 1, s - 1 });
            vs[f + 1][s - 1] = true;
            fathers[f + 1][s - 1] = { f, s };
        }
        if (f - 1 >= 0 and s + 1 < 8 and vs[f - 1][s + 1] == false) {
            q.push({ f - 1, s + 1 });
            vs[f - 1][s + 1] = true;
            fathers[f - 1][s + 1] = { f, s };
        }
        if (f + 1 < 8 and s + 1 < 8 and vs[f + 1][s + 1] == false) {
            q.push({ f + 1, s + 1 });
            vs[f + 1][s + 1] = true;
            fathers[f + 1][s + 1] = { f, s };
        }
    }

    vector<string> path;
    pair<ll, ll> crr = target;
    fathers[src.first][src.second] = { -1, -1 };

    while (fathers[crr.first][crr.second] != make_pair(-1LL, -1LL)) {
        auto father = fathers[crr.first][crr.second];

        if (father.first == crr.first - 1 && father.second == crr.second)
            path.push_back("D");
        else if (father.first == crr.first + 1 && father.second == crr.second)
            path.push_back("U");
        else if (father.first == crr.first && father.second == crr.second - 1)
            path.push_back("R");
        else if (father.first == crr.first && father.second == crr.second + 1)
            path.push_back("L");
        else if (father.first == crr.first - 1 && father.second == crr.second - 1)
            path.push_back("RD");
        else if (father.first == crr.first - 1 && father.second == crr.second + 1)
            path.push_back("LD");
        else if (father.first == crr.first + 1 && father.second == crr.second - 1)
            path.push_back("RU");
        else if (father.first == crr.first + 1 && father.second == crr.second + 1)
            path.push_back("LU");

        crr = father;
    }
    reverse(path.begin(), path.end());
    return path;
}

void solution(ll& T) {
    string s, t; cin >> s >> t;
    pair<ll, ll> start = converter(s);
    pair<ll, ll> target = converter(t);
    // cout<<start.first<<" "<<start.second<<endl;
    // cout<<target.first<<" "<<target.second<<endl;
    auto path = bfs(start, target);
    cout<<path.size()<<endl;
    for(auto x: path){
        cout<<x<<endl;
    }
}

signed main() {
    Parvez();
    ll TT = 1;
    // cin>>TT;
    for (ll T = 1;T <= TT;T++)
        solution(T);
    return 0;
}