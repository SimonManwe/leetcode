use crate::Solution;

fn merge_sort(mut array: Vec<i32>) -> Vec<i32> {
    if array.len() <= 1 {
        return array;
    }

    let midpoint = array.len() / 2;
    let left_half = merge_sort(array[..midpoint].to_vec());
    let right_half = merge_sort(array[midpoint..].to_vec());

    return merge(left_half, right_half);
}

fn merge(left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
    let mut merged_array: Vec<i32> = Vec::with_capacity(left.len() + right.len());

    let (mut i, mut j) = (0, 0);

    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            merged_array.push(left[i]);
            i += 1;
        } else {
            merged_array.push(right[j]);
            j += 1;
        }
    }

    merged_array.extend_from_slice(&left[i..]);
    merged_array.extend_from_slice(&right[j..]);

    return merged_array;
}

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
}
