use crate::Solution;

impl Solution {
    pub fn set_mismatch(nums: Vec<i32>) -> Vec<i32> {
        use std::collections::HashSet;

        let mut duplicate: i32 = 0;
        let mut missing: i32 = 0;

        let desired_sum = (nums.len() * (nums.len() + 1) / 2) as i32;

        // test if fold is quicker instead of computing inside the loop
        let actual_sum: i32 = nums.iter().fold(0, |acc, x| acc + x);

        let mut seen_nums: HashSet<i32> = HashSet::new();

        for i in 0..nums.len() {
            let curr_num = nums[i];

            if seen_nums.contains(&curr_num) {
                duplicate = curr_num;
                break;
            } else {
                seen_nums.insert(curr_num);
            }
        }

        if actual_sum > desired_sum {
            missing = duplicate - (actual_sum - desired_sum);
        } else if actual_sum < desired_sum {
            missing = duplicate + (desired_sum - actual_sum);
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

        let random_input = Vec::from([9, 2, 8, 4, 7, 5, 3, 5, 1]);
        assert_eq!(Vec::from([5, 6]), Solution::set_mismatch(random_input));
    }

    #[test]
    fn test_non_neighbor_missing() {
        let input = Vec::from([3, 2, 3, 4, 6, 5]);
        assert_eq!(Vec::from([3, 1]), Solution::set_mismatch(input));
    }
}
