use crate::Solution;

impl Solution {
    pub fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
        let mut missing_checker = vec![1; nums.len()];

        for num in &nums {
            if missing_checker[*num as usize - 1] == 1 {
                missing_checker[*num as usize - 1] = 0;
            }
        }

        for i in 1..missing_checker.len() + 1 {
            if missing_checker[i - 1] == 1 {
                missing_checker[i - 1] = i as i32;
            }
        }

        missing_checker.retain(|&x| x != 0);

        missing_checker
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_disappeared_numbers() {
        let input = Vec::from([4, 3, 2, 7, 8, 2, 3, 1]);

        assert_eq!(Solution::find_disappeared_numbers(input), Vec::from([5, 6]));
    }

    #[test]
    fn test_with_short_input() {
        let input = Vec::from([1, 1]);

        assert_eq!(Solution::find_disappeared_numbers(input), Vec::from([2]));
    }
}
