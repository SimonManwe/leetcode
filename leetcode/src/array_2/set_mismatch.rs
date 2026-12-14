use crate::Solution;

impl Solution {
    pub fn set_mismatch(nums: Vec<i32>) -> Vec<i32> {
        let mut result = Vec::from([0, 0]);

        let mut seen_nums = vec![false; nums.len() + 1];

        // find duplicate and add seen nums to vec
        for num in nums {
            if seen_nums[num as usize] {
                result[0] = num;
            }
            seen_nums[num as usize] = true;
        }

        // get not seen value from checker
        for i in 1..seen_nums.len() {
            if !seen_nums[i] {
                result[1] = i as i32;
                break;
            }
        }

        return result;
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

        let random_input = Vec::from([9, 2, 8, 4, 7, 5, 3, 5, 1]);
        assert_eq!(Vec::from([5, 6]), Solution::set_mismatch(random_input));
    }

    #[test]
    fn test_non_neighbor_missing() {
        let input = Vec::from([3, 2, 3, 4, 6, 5]);
        assert_eq!(Vec::from([3, 1]), Solution::set_mismatch(input));
    }
}
