#include <bits/stdc++.h>
#include <vector>
using namespace std;
template <class T> inline istream &operator>>(istream &in, vector<T> &v) {
    for (T &x : v) {
        in >> x;
    }
    return in;
}
template <class T> inline ostream &operator<<(ostream &out, vector<T> &v) {
    if (v.empty())
        return out;
    for (size_t i = 0; i < v.size() - 1; i++) {
        out << v[i] << ' ';
    }
    out << v[v.size() - 1];
    return out;
}
struct TreeNode {
    int val;
    TreeNode *left;
    TreeNode *right;
    TreeNode() : val(0), left(nullptr), right(nullptr) {}
    TreeNode(int x) : val(x), left(nullptr), right(nullptr) {}
    TreeNode(int x, TreeNode *left, TreeNode *right)
        : val(x), left(left), right(right) {}
};
class Solution {
  public:
    int maxProduct(TreeNode *root) {
        long long total = sum_fn(root);
        long long ans = 0;
        return subtree_sum(root, total, ans) % ((long long)1e9 + 7);
    }
    long long sum_fn(TreeNode *root) {
        if (root == nullptr)
            return 0;
        return root->val + sum_fn(root->left) + sum_fn(root->right);
    }
    long long subtree_sum(TreeNode *root, long long &total, long long &ans) {
        if (root == nullptr)
            return 0;
        long long sum = root->val + subtree_sum(root->left, total, ans) +
                        subtree_sum(root->right, total, ans);
        ans = max(ans, sum * (total - sum));
        return sum;
    }
};
signed main() {
    Solution s;
    return 0;
}