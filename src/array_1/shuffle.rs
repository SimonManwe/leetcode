use crate::Solution;

impl Solution {
    pub fn shuffle(nums: Vec<i32>, n: i32) -> Vec<i32> {
        let n = n as usize;
        // With capacity to avoid reallocation or allocating to much memory
        let mut result = Vec::with_capacity(nums.len());

        let first_half = &nums[..n];
        let end_half = &nums[n..];

        for i in 0..n {
            result.extend_from_slice(&[first_half[i], end_half[i]]);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shuffle() {
        assert_eq!(
            Solution::shuffle(vec![1, 2, 3, 4, 5, 6], 3),
            vec![1, 4, 2, 5, 3, 6]
        )
    }
}
