fn main() {
    println!("🦀 Hello, Rust!");
    
    // Your Rust learning journey starts here!
    // Try running: cargo run
    // Try testing: cargo test
    // Try linting: cargo clippy
    // Try formatting: cargo fmt
    
    let greeting = greet("Rustacean");
    println!("{}", greeting);
}

/// Creates a personalized greeting message
fn greet(name: &str) -> String {
    format!("Welcome to Rust, {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        let result = greet("World");
        assert_eq!(result, "Welcome to Rust, World!");
    }
}
