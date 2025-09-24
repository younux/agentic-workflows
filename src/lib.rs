use std::env;
use std::io;

/// Returns the user's name.
///
/// First checks for a USERNAME environment variable.
/// If the environment variable is not set, prompts the user for input.
///
/// # Examples
///
/// ```no_run
/// // With environment variable:
/// std::env::set_var("USERNAME", "Bob");
/// let name = sample_app::get_user_name();
/// assert_eq!(name, "Bob");
/// ```
pub fn get_user_name() -> String {
    // Check for USERNAME environment variable
    if let Ok(name) = env::var("USERNAME") {
        if !name.is_empty() {
            return name;
        }
    }

    // Fall back to user input if env var is not set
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

    #[test]
    fn test_get_greeting() {
        assert_eq!(get_greeting("Alice"), "Hello, Alice!");
    }

    #[test]
    fn test_get_user_name_from_env() {
        // Set the USERNAME environment variable
        env::set_var("USERNAME", "TestUser");

        // Check if get_user_name returns the env var value
        assert_eq!(get_user_name(), "TestUser");

        // Clean up by removing the environment variable
        env::remove_var("USERNAME");
    }
}
