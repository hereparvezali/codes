#include <bits/stdc++.h>
#include <vector>
using namespace std;

class Solution {
  public:
    vector<int> subarraySum(vector<int> &arr, int target) {
        int i = 0, j = 0, sum = 0;
        int n = arr.size();
        while (i < n && j <= n) {
            if (sum == target) {
                return {i + 1, j};
            }
            if (sum < target) {
                sum += arr[j];
                j++;
            } else {
                sum -= arr[i];
                i++;
            }
            cout << sum << endl;
        }
        return {-1};
    }
};

int main() {
    Solution s;
    vector<int> v{12, 18, 5, 11, 30, 5};
    for (auto x : s.subarraySum(v, 69)) {
        cout << x << ' ';
    }
}
