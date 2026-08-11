// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}
struct Solution;
impl Solution {
    pub fn rotate_right(head: Option<Box<ListNode>>, mut k: i32) -> Option<Box<ListNode>> {
        let mut length = 0;
        let mut curr = head.clone();
        while let Some(nd) = curr {
            length += 1;
            curr = nd.next;
        }
        k %= length;

        let mut new_curr = head.clone();
        let mut new_head = new_curr.clone();

        while let Some(mut nd) = new_curr {
            length -= 1;
            new_curr = nd.next;
            if length == k {
                nd.next = None;
                new_head = new_curr.clone();
            }
        }
        new_curr.unwrap().next = head;

        println!("{:?}", length);

        new_head
    }
}

fn main() {}
