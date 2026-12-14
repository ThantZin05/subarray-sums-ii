## 1. Problem Description

The task is to count how many contiguous subarrays have a sum equal to the given target value.

The input contains the number of values and the target sum, followed by the array values. We need to check all possible contiguous subarrays and count how many of them have exactly the target sum.

For example, with the array `2 -1 3 5 -2` and a target sum of `7`, there are two matching subarrays. The output is:

```text
2
```

The main challenge is counting the matching subarrays efficiently. Checking every possible subarray separately would take too much time for large inputs, so I used prefix sums and a map to remember earlier sums.

## 2. Algorithms

I implemented two different algorithms to solve this problem.

### Algorithm 1 – HashMap

This is my main solution because the assigned topic is Membership Structures.

I use a `HashMap` to store prefix sums and how many times each prefix sum has appeared. A prefix sum is the sum of all values from the beginning of the array up to the current position.

At the beginning, I insert the prefix sum `0` with a count of `1`. This is needed because a subarray can start at the first element of the array.

Then I go through the values one by one and update the current prefix sum. I calculate `current_sum - target` and check whether this value already exists in the HashMap. If it exists, its stored count tells me how many earlier positions can form a subarray with the required sum ending at the current position. I add that count to the answer.

After checking, I increase the frequency of the current prefix sum in the HashMap. I do this after the lookup so that the current position is not counted as an empty subarray when the target is zero.

The HashMap is useful here because I only need to check whether a prefix sum exists and retrieve its frequency. I do not need the keys to be sorted.

### Algorithm 2 – BTreeMap

The second algorithm uses a `BTreeMap` instead of a HashMap.

The logic is almost the same. I store each prefix sum and its frequency, calculate the required previous prefix sum, and check whether it exists in the map. If it exists, I add its frequency to the answer. Then I update the frequency of the current prefix sum.

The main difference is the data structure. A `BTreeMap` keeps its keys in sorted order, while a HashMap does not. This makes the BTreeMap lookup and insertion O(log n), whereas the HashMap operations are O(1) on average. I used BTreeMap as a comparison to see how the two map structures perform with the same algorithm.

## 3. Correctness

Both algorithms use the same prefix-sum idea.

If the current prefix sum is `current_sum`, a previous prefix sum must be equal to `current_sum - target` for the subarray between those two positions to have the target sum.

The map stores the frequency of every previous prefix sum. Therefore, when the required sum is found, its frequency is the number of matching subarrays that end at the current position.

The initial entry `0` with a count of `1` also makes it possible to count subarrays that start at the first element. I check the map before adding the current prefix sum, so the algorithm only counts non-empty subarrays.

Each subarray is counted when its last element is processed. This means it is counted once and is not counted again at another position. Both implementations follow the same steps, so they produce the same result.

I also added unit tests for the sample input, zero target, negative values, cases with no matching subarrays, and comparisons between both algorithms. The benchmark checks both results against the expected output files downloaded by the professor's template.

## 4. Time and Space Complexity

Let `n` be the number of values in the array.

- HashMap: O(n) average time, because each value requires a constant-time average lookup and insertion.
- BTreeMap: O(n log n) time, because each lookup and insertion takes O(log n).
- Space complexity for both algorithms: O(n), because the maps can store up to n + 1 different prefix sums.

I used `i64` for the prefix sums and the answer. This is important because the number of matching subarrays can be much larger than the number of input values. For example, one of the test cases has 200,000 values and produces 20,000,100,000 matching subarrays, which does not fit in a 32-bit integer.

## 5. Benchmark Results

I tested both algorithms using all 28 CSES test inputs provided by the template.

Each algorithm was measured seven times for every test case, after one warm-up run. I used the median execution time to reduce the effect of temporary variations in execution time. Before measuring, the benchmark also checks that both algorithms produce the expected output from the corresponding `.out` file.

The benchmark lists the files in alphabetical order. This is why files such as `10.in` and `11.in` appear before `2.in`.

The benchmark results were:

**Test case 1 – `1.in`**
- Number of values: 100
- Target sum: 50
- Matching subarrays: 51
- HashMap: 0.006 ms
- BTreeMap: 0.006 ms

**Test case 2 – `10.in`**
- Number of values: 131,072
- Target sum: 107,897
- Matching subarrays: 131,072
- HashMap: 13.407 ms
- BTreeMap: 26.393 ms

**Test case 3 – `11.in`**
- Number of values: 131,072
- Target sum: 126,271
- Matching subarrays: 131,072
- HashMap: 13.256 ms
- BTreeMap: 25.142 ms

**Test case 4 – `12.in`**
- Number of values: 200,000
- Target sum: 107,897
- Matching subarrays: 199,999
- HashMap: 15.063 ms
- BTreeMap: 37.964 ms

**Test case 5 – `13.in`**
- Number of values: 200,000
- Target sum: 100,000
- Matching subarrays: 0
- HashMap: 15.005 ms
- BTreeMap: 37.802 ms

**Test case 6 – `14.in`**
- Number of values: 200,000
- Target sum: 100,000
- Matching subarrays: 0
- HashMap: 15.102 ms
- BTreeMap: 38.358 ms

**Test case 7 – `15.in`**
- Number of values: 200,000
- Target sum: 100,000
- Matching subarrays: 0
- HashMap: 16.324 ms
- BTreeMap: 38.513 ms

**Test case 8 – `16.in`**
- Number of values: 5
- Target sum: 0
- Matching subarrays: 15
- HashMap: 0.000 ms
- BTreeMap: 0.000 ms

**Test case 9 – `17.in`**
- Number of values: 20
- Target sum: 536,870,912
- Matching subarrays: 19
- HashMap: 0.001 ms
- BTreeMap: 0.001 ms

**Test case 10 – `18.in`**
- Number of values: 131,072
- Target sum: 136,607
- Matching subarrays: 131,072
- HashMap: 11.787 ms
- BTreeMap: 23.355 ms

**Test case 11 – `19.in`**
- Number of values: 200,000
- Target sum: 562,841
- Matching subarrays: 200,000
- HashMap: 14.952 ms
- BTreeMap: 38.609 ms

**Test case 12 – `2.in`**
- Number of values: 100
- Target sum: 1,000,000,000
- Matching subarrays: 100
- HashMap: 0.005 ms
- BTreeMap: 0.006 ms

**Test case 13 – `20.in`**
- Number of values: 107,897
- Target sum: 107,897
- Matching subarrays: 107,897
- HashMap: 6.115 ms
- BTreeMap: 19.691 ms

**Test case 14 – `21.in`**
- Number of values: 200,000
- Target sum: 202,409
- Matching subarrays: 199,998
- HashMap: 15.062 ms
- BTreeMap: 39.015 ms

**Test case 15 – `22.in`**
- Number of values: 200,000
- Target sum: 202,409
- Matching subarrays: 0
- HashMap: 15.133 ms
- BTreeMap: 38.137 ms

**Test case 16 – `23.in`**
- Number of values: 200,000
- Target sum: 10,273
- Matching subarrays: 0
- HashMap: 15.308 ms
- BTreeMap: 38.783 ms

**Test case 17 – `24.in`**
- Number of values: 5
- Target sum: 2
- Matching subarrays: 3
- HashMap: 0.000 ms
- BTreeMap: 0.000 ms

**Test case 18 – `25.in`**
- Number of values: 200,000
- Target sum: 1
- Matching subarrays: 104,671
- HashMap: 8.882 ms
- BTreeMap: 28.885 ms

**Test case 19 – `26.in`**
- Number of values: 200,000
- Target sum: 1
- Matching subarrays: 104,859
- HashMap: 8.636 ms
- BTreeMap: 28.040 ms

**Test case 20 – `27.in`**
- Number of values: 200,000
- Target sum: 0
- Matching subarrays: 6,341,575,890
- HashMap: 8.250 ms
- BTreeMap: 29.764 ms

**Test case 21 – `28.in`**
- Number of values: 200,000
- Target sum: 0
- Matching subarrays: 0
- HashMap: 11.696 ms
- BTreeMap: 39.403 ms

**Test case 22 – `3.in`**
- Number of values: 100
- Target sum: 0
- Matching subarrays: 5,050
- HashMap: 0.003 ms
- BTreeMap: 0.001 ms

**Test case 23 – `4.in`**
- Number of values: 100
- Target sum: 4
- Matching subarrays: 53
- HashMap: 0.005 ms
- BTreeMap: 0.004 ms

**Test case 24 – `5.in`**
- Number of values: 200,000
- Target sum: 100,000
- Matching subarrays: 100,001
- HashMap: 14.069 ms
- BTreeMap: 29.288 ms

**Test case 25 – `6.in`**
- Number of values: 200,000
- Target sum: 1,000,000,000
- Matching subarrays: 200,000
- HashMap: 12.277 ms
- BTreeMap: 39.539 ms

**Test case 26 – `7.in`**
- Number of values: 200,000
- Target sum: 0
- Matching subarrays: 20,000,100,000
- HashMap: 5.741 ms
- BTreeMap: 1.542 ms

**Test case 27 – `8.in`**
- Number of values: 200,000
- Target sum: 39
- Matching subarrays: 903,601
- HashMap: 8.071 ms
- BTreeMap: 28.466 ms

**Test case 28 – `9.in`**
- Number of values: 131,072
- Target sum: 199,999
- Matching subarrays: 131,072
- HashMap: 9.870 ms
- BTreeMap: 26.674 ms

The small test cases finished very quickly, so the difference between the two algorithms is not very meaningful for those inputs.

Looking at the 21 larger test cases, the median execution time was 13.256 ms for the HashMap and 29.764 ms for the BTreeMap. The HashMap was faster in 20 of these 21 cases. The BTreeMap was faster in Test case 26, where it took 1.542 ms compared with 5.741 ms for the HashMap.

The main reason for the overall difference is that HashMap provides average O(1) lookup and insertion, while BTreeMap keeps its keys sorted and takes O(log n) for these operations. The BTreeMap result in Test case 26 was an exception in my measurements. I cannot conclude from this benchmark alone exactly why it was faster for that input, so I treat it as a result from that particular test rather than a general rule.

These timings depend on the input and the hardware used for testing. They should therefore be treated as measurements from my machine rather than universal performance results.

## 6. Conclusion

In this deliverable, I implemented two approaches for counting subarrays with a given sum using prefix sums and a map to store previous frequencies.

The HashMap is my main solution because the task belongs to the Membership Structures topic. It provides fast average lookup and insertion, which makes the overall algorithm O(n) on average. The BTreeMap uses the same logic but keeps its keys sorted, so its operations take O(log n).

Both algorithms produced the expected results in the benchmark checks. The HashMap was faster in most of the large test cases, although the BTreeMap was faster in one case. Through this task, I learned how prefix sums can be combined with a membership structure to count subarrays without checking every possible subarray separately.
