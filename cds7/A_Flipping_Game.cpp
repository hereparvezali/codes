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
    ll cnt = 0;
    pair<ll, ll> mx = { 0, 0 };
    ll mns = 0;
    ll ans = 0;
    vll v(n); cin >> v;
    if(count(all(v), 1)==n){
        cout<<n-1<<endl; return;
    }
    for (ll i = 0; i < n; i++) {
        ll x = v[i];

        if (x == 0) {
            cnt += 1;
            if (cnt > mx.first) {
                mx = { cnt, mns };
            }
        } else {
            cnt -= 1;
            mns += 1;
        }

        if (cnt < 0) {
            cnt = 0;
            mns = 0;
        }
    }
    // cout<<mx.first<<" "<<mx.second<<endl;
    cout << mx.first + count(all(v), 1)<< endl;
}

signed main() {
    Parvez();
    ll TT = 1;
    // cin>>TT;
    for (ll T = 1;T <= TT;T++)
        solution(T);
    return 0;
}