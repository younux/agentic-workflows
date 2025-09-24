use std::env;
use std::io;

/// Returns the user's name from environment variable or by asking for input.
///
/// This function first checks for a USERNAME environment variable.
/// If it exists, that value is used. Otherwise, it prompts the user for input.
///
/// # Examples
///
/// ```
/// // This will either use the USERNAME env var or prompt for input
/// let name = sample_app::get_user_name();
/// ```
pub fn get_user_name() -> String {
    // Check for USERNAME environment variable
    if let Ok(name) = env::var("USERNAME") {
        if !name.trim().is_empty() {
            return name;
        }
    }

    // If environment variable is not set or empty, ask for input
    let mut name = String::new();
    println!("What is your name?");

    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read input");

    // Trim whitespace and newlines
    name.trim().to_string()
}

/// Returns a personalized greeting message.
///
/// # Examples
///
/// ```
/// let message = sample_app::get_greeting("Alice");
/// assert_eq!(message, "Hello, Alice!");
/// ```
pub fn get_greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_get_greeting() {
        assert_eq!(get_greeting("Alice"), "Hello, Alice!");
    }

    #[test]
    fn test_get_user_name_from_env() {
        // Set environment variable for this test
        env::set_var("USERNAME", "TestUser");

        // Function should use the environment variable
        let name = get_user_name();

        // Clean up
        env::remove_var("USERNAME");

        assert_eq!(name, "TestUser");
    }
}
