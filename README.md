# Rust Permutation Calculator

A small Rust program that calculates the number of permutations \( P(n, r) \), i.e. the number of ways to order `r` elements chosen from `n` distinct elements:

P(n, r) = n! / (n - r)!

The core function:

fn permutation(n: u64, r: u64) -> u64 {
    if r > n {
        return 0;
    }
    (n - r + 1..=n).product()
}

In `main`, it computes how many ways you can order 5 people out of 20 and prints the result.

## Build and Run

You can compile and run this in two ways.

### 1. Using `rustc` directly

Save the code as `main.rs` and run:

rustc main.rs
./main

### 2. Using Cargo (recommended)

If this is inside a Cargo project (e.g. in `src/main.rs`):

cargo run

## Example Output

From 20 people you can order 5 people into 1_860_480_000 groups
