//! # Exercise 2: Array Summary Tuple
//!
//! Implement `array_stats`: given an array of four `i32` values, loop over the
//! array with `for` and return a 3-tuple `(min, max, sum)`.

pub fn array_stats(values: [i32; 4]) -> (i32, i32, i32) {
    // Initialize min and max from `values[0]` so all-negative arrays work too.
    let mut min = values[0];
    let mut max = values[0];
    let mut sum = 0;

    for value in values {
        if value < min {
            min = value;
        }
        if value > max {
            max = value;
        }
        sum += value;
    }

    (min, max, sum)
}
