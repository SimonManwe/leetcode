use crate::Solution;

impl Solution {
    pub fn smaller_numbers_than_current(nums: Vec<i32>) -> Vec<i32> {
        let mut result = vec![0; nums.len()];
        for i in 0..nums.len() {
            for j in 0..nums.len() {
                if nums[i] > nums[j] {
                    result[i] += 1;
                }
            }
        }

        return result;
    }

    pub fn smaller_numbers_than_current_optimized(nums: Vec<i32>) -> Vec<i32> {
        const MAX_NUM_COUNTER_SIZE: usize = 102;

        let mut num_counter = [0; MAX_NUM_COUNTER_SIZE];

        for &num in nums.iter() {
            num_counter[num as usize + 1] += 1;
        }
        for i in 1..MAX_NUM_COUNTER_SIZE {
            num_counter[i] += num_counter[i - 1];
        }
        println!("{:?}", num_counter);
        nums.iter().map(|&num| num_counter[num as usize]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smaller_numbers_than_current() {
        let input = Vec::from([8, 1, 2, 2, 3]);

        assert_eq!(
            Vec::from([4, 0, 1, 1, 3]),
            Solution::smaller_numbers_than_current(input)
        );
    }

    #[test]
    fn test_optimized() {
        let input = Vec::from([8, 1, 2, 2, 3]);

        assert_eq!(
            Vec::from([4, 0, 1, 1, 3]),
            Solution::smaller_numbers_than_current_optimized(input)
        );
    }
}
