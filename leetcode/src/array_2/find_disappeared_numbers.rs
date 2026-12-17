use crate::Solution;

impl Solution {
    pub fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
        // len() + 1 as range is excludes the tail value
        let mut result: Vec<i32> = (1..nums.len() as i32 + 1).collect();

        for num in nums {
            if num == result[num as usize - 1] {
                result[num as usize - 1] = 0;
            }
        }

        result.retain(|&x| x != 0);

        result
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
