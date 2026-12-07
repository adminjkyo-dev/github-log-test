# ESOBGit file size QA sample

This dependency-free Rust library uses synthetic file sizes for an ESOBGit QA
exercise. It sums sizes in bytes and reports whether the total strictly exceeds
a supplied limit. If the sum exceeds the range of `u64`, it returns an overflow
error.

Run the tests with `cargo test --offline`.
