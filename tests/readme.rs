//! # README
//!
//! The example README.md shows is examples/hello.rs, which cargo builds:
//! this test keeps the two the same.

#[test]
fn readme_shows_the_hello_example() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    let example = include_str!("../examples/hello.rs").replace("\r\n", "\n");
    let code = &example[example.find("\nuse ").expect("an import") + 1..];
    let block = format!("```rust\n{code}```\n");

    assert!(readme.contains(&block), "README.md differs from hello.rs");
}
