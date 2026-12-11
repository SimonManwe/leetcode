use crate::Solution;

impl Solution {
    pub fn max_consecutive_ones(nums: Vec<i32>) -> i32 {
        let mut curr_max: i32 = 0;

        let mut streak = 0;
        for i in nums {
            if i == 0 {
                streak = 0;
            } else {
                streak += 1;
            }

            if streak > curr_max {
                curr_max = streak;
            }
        }

        curr_max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_happy_path() {
        let input = Vec::from([1, 1, 0, 1, 1, 1]);

        assert_eq!(3, Solution::max_consecutive_ones(input));

        let input_two = Vec::from([1, 0, 1, 1, 0, 1]);

        assert_eq!(2, Solution::max_consecutive_ones(input_two));
    }
}
