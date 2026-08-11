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


void solution(ll& T) {

    ll n; cin >> n;

    if (n == 1) {
        cout << "1" << endl;
        return;
    }

    ll ans = n * (n - 1);
    for (ll i = n - 2; i >= 2; i--) {
        ans = max(ans, lcm(lcm(n, n - 1), i));
    }

    for (ll i = n - 3; i >= 2; i--) {
        ans = max(ans, lcm(lcm(n, n - 2), i));
    }

    for (ll i = n - 3; i >= 2; i--) {
        ans = max(ans, lcm(lcm(n - 1, n - 2), i));
    }

    cout << ans << endl;
}


signed main() {
    Parvez();
    ll TT = 1;
    // cin>>TT;
    for (ll T = 1;T <= TT;T++)
        solution(T);
    return 0;
}