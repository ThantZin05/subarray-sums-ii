use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// ------------------------------------------------------------
// Algorithm 1: HashMap
// Count how many earlier prefix sums can form the target sum.
// ------------------------------------------------------------

fn count_subarrays_hashmap(values: &[i64], target: i64) -> i64 {
    let mut prefix_counts: HashMap<i64, i64> = HashMap::new();
    prefix_counts.insert(0, 1);

    let mut prefix_sum = 0_i64;
    let mut answer = 0_i64;

    for &value in values {
        prefix_sum += value;

        let needed = prefix_sum - target;
        if let Some(&count) = prefix_counts.get(&needed) {
            answer += count;
        }

        *prefix_counts.entry(prefix_sum).or_insert(0) += 1;
    }

    answer
}

// ------------------------------------------------------------
// Algorithm 2: BTreeMap
// Use a sorted map to store the frequencies of prefix sums.
// ------------------------------------------------------------

fn count_subarrays_btreemap(values: &[i64], target: i64) -> i64 {
    let mut prefix_counts: BTreeMap<i64, i64> = BTreeMap::new();
    prefix_counts.insert(0, 1);

    let mut prefix_sum = 0_i64;
    let mut answer = 0_i64;

    for &value in values {
        prefix_sum += value;

        let needed = prefix_sum - target;
        if let Some(&count) = prefix_counts.get(&needed) {
            answer += count;
        }

        *prefix_counts.entry(prefix_sum).or_insert(0) += 1;
    }

    answer
}

// ------------------------------------------------------------
// Input parsing: first read n and the target sum,
// followed by the n array values.
// ------------------------------------------------------------

fn parse_input(input: &str) -> (usize, i64, Vec<i64>) {
    let mut tokens = input.split_whitespace();

    let n: usize = tokens
        .next()
        .expect("Missing number of values")
        .parse()
        .expect("Invalid number of values");

    let target: i64 = tokens
        .next()
        .expect("Missing target sum")
        .parse()
        .expect("Invalid target sum");

    let values: Vec<i64> = tokens
        .take(n)
        .map(|token| token.parse().expect("Invalid array value"))
        .collect();

    assert!(n > 0, "The array must contain at least one value");
    assert_eq!(values.len(), n, "Incorrect number of array values");

    (n, target, values)
}

// ------------------------------------------------------------
// Benchmark: Each algorithm is measured 7 times per input file.
// The median measurement is reported.
// ------------------------------------------------------------

fn median_time<F>(mut algorithm: F, repetitions: usize) -> Duration
where
    F: FnMut() -> i64,
{
    assert!(repetitions > 0, "At least one measurement is required");

    // One warm-up run is not included in the measurements.
    std::hint::black_box(algorithm());

    let mut measurements = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
        let result = algorithm();
        std::hint::black_box(result);
        measurements.push(start.elapsed());
    }

    measurements.sort_unstable();
    measurements[measurements.len() / 2]
}

fn find_input_files(directory: &Path) -> Vec<PathBuf> {
    let mut input_files = Vec::new();

    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Could not read {}: {}", directory.display(), error);
            return input_files;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();

                if path.extension().and_then(|extension| extension.to_str()) == Some("in")
                    && path.with_extension("out").exists()
                {
                    input_files.push(path);
                }
            }
            Err(error) => eprintln!("Could not read a directory entry: {}", error),
        }
    }

    input_files.sort();
    input_files
}

fn run_benchmark() {
    let repetitions = 7;
    let input_directory = Path::new("tests/inout");
    let input_files = find_input_files(input_directory);

    println!("Subarray Sums II benchmark");
    println!("Measurements per algorithm: {}", repetitions);
    println!("Reported measurement: median of {} runs", repetitions);
    println!();

    if input_files.is_empty() {
        eprintln!(
            "No .in files found in {}. Check that the CSES test files have been downloaded.",
            input_directory.display()
        );
        return;
    }

    for (index, filename) in input_files.iter().enumerate() {
        let input_text = match fs::read_to_string(filename) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("Could not read {}: {}", filename.display(), error);
                continue;
            }
        };

        let expected: i64 = fs::read_to_string(filename.with_extension("out"))
            .expect("Could not read expected output")
            .trim()
            .parse()
            .expect("Invalid expected output");

        let (n, target, values) = parse_input(&input_text);

        // Verify that both algorithms produce the expected answer.
        let hashmap_result = count_subarrays_hashmap(&values, target);
        let btreemap_result = count_subarrays_btreemap(&values, target);

        assert_eq!(
            hashmap_result,
            expected,
            "HashMap result is incorrect for {}",
            filename.display()
        );

        assert_eq!(
            btreemap_result,
            expected,
            "BTreeMap result is incorrect for {}",
            filename.display()
        );

        // Benchmark both algorithms on the same input.
        let hashmap_time = median_time(|| count_subarrays_hashmap(&values, target), repetitions);
        let btreemap_time = median_time(|| count_subarrays_btreemap(&values, target), repetitions);

        let hashmap_ms = hashmap_time.as_secs_f64() * 1_000.0;
        let btreemap_ms = btreemap_time.as_secs_f64() * 1_000.0;

        let test_name = filename
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_else(|| "unknown".into());

        println!("Test case {}: {}", index + 1, test_name);
        println!("Number of values: {}", n);
        println!("Target sum: {}", target);
        println!("Number of matching subarrays: {}", expected);
        println!("HashMap: {:.3} ms", hashmap_ms);
        println!("BTreeMap: {:.3} ms", btreemap_ms);
        println!();
    }
}

// ------------------------------------------------------------
// Main: normal CSES mode or benchmark mode.
// ------------------------------------------------------------

// CSES problem: https://cses.fi/problemset/task/1661/

fn main() {
    if std::env::args().any(|argument| argument == "--benchmark") {
        run_benchmark();
        return;
    }

    let mut input = String::new();

    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let (_n, target, values) = parse_input(&input);
    let answer = count_subarrays_hashmap(&values, target);

    println!("{}", answer);
}

// ------------------------------------------------------------
// Unit tests for both algorithms and the input parser.
// ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::{count_subarrays_btreemap, count_subarrays_hashmap, parse_input};

    #[test]
    fn sample_input_returns_two() {
        let values = vec![2, -1, 3, 5, -2];

        assert_eq!(count_subarrays_hashmap(&values, 7), 2);
        assert_eq!(count_subarrays_btreemap(&values, 7), 2);
    }

    #[test]
    fn no_matching_subarray_returns_zero() {
        let values = vec![1, 2, 3];

        assert_eq!(count_subarrays_hashmap(&values, 10), 0);
        assert_eq!(count_subarrays_btreemap(&values, 10), 0);
    }

    #[test]
    fn one_value_matches_target() {
        let values = vec![5];

        assert_eq!(count_subarrays_hashmap(&values, 5), 1);
        assert_eq!(count_subarrays_btreemap(&values, 5), 1);
    }

    #[test]
    fn negative_values_are_supported() {
        let values = vec![1, -1, 1, -1];

        assert_eq!(count_subarrays_hashmap(&values, 0), 4);
        assert_eq!(count_subarrays_btreemap(&values, 0), 4);
    }

    #[test]
    fn repeated_zero_values() {
        let values = vec![0, 0, 0];

        assert_eq!(count_subarrays_hashmap(&values, 0), 6);
        assert_eq!(count_subarrays_btreemap(&values, 0), 6);
    }

    #[test]
    fn negative_target_is_supported() {
        let values = vec![-2, 1, -1, 2, -2];

        assert_eq!(count_subarrays_hashmap(&values, -2), 4);
        assert_eq!(count_subarrays_btreemap(&values, -2), 4);
    }

    #[test]
    fn both_algorithms_agree_on_various_inputs() {
        let test_cases = vec![
            (vec![2, -1, 3, 5, -2], 7),
            (vec![0, 0, 0], 0),
            (vec![1, -1, 1, -1], 0),
            (vec![4, 5, 6, 7], 10),
            (vec![-5, -2, 3, 1, -1], -3),
        ];

        for (values, target) in test_cases {
            assert_eq!(
                count_subarrays_hashmap(&values, target),
                count_subarrays_btreemap(&values, target)
            );
        }
    }

    #[test]
    fn parser_reads_n_target_and_values() {
        let (n, target, values) = parse_input("5 7\n2 -1 3 5 -2\n");

        assert_eq!(n, 5);
        assert_eq!(target, 7);
        assert_eq!(values, vec![2, -1, 3, 5, -2]);
    }
}
