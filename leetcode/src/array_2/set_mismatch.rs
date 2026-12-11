use crate::Solution;

impl Solution {
    pub fn set_mismatch(nums: Vec<i32>) -> Vec<i32> {
        let mut duplicate: i32 = 0;
        let mut missing: i32 = 0;

        for i in 0..nums.len() {
            if nums[i] as usize > i + 1 {
                duplicate = nums[i];
                missing = duplicate - 1;
                break;
            }

            if nums[i] == nums[i + 1] {
                duplicate = nums[i];
                missing = duplicate + 1;
                break;
            }
        }
        Vec::from([duplicate, missing])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_mismatch() {
        let input = Vec::from([1, 2, 2, 4]);

        assert_eq!(Vec::from([2, 3]), Solution::set_mismatch(input));

        let second_input = Vec::from([1, 1]);

        assert_eq!(Vec::from([1, 2]), Solution::set_mismatch(second_input));
    }

    #[test]
    fn test_weird_cases() {
        let input = Vec::from([2, 2]);

        assert_eq!(Vec::from([2, 1]), Solution::set_mismatch(input));

        let reversed_input = Vec::from([3, 2, 2]);

        assert_eq!(Vec::from([2, 1]), Solution::set_mismatch(reversed_input));

        let random_input = Vec::from([9, 2, 8, 4, 7, 2, 5, 3, 5, 1]);
        assert_eq!(Vec::from([5, 6]), Solution::set_mismatch(random_input));
    }
}
