use std::io;

/// Asks for and returns the user's name.
pub fn get_user_name() -> String {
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
/// assert_eq!(message, "Good morning, Alice!");
/// ```
pub fn get_greeting(name: &str) -> String {
    format!("Good morning, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_greeting() {
        assert_eq!(get_greeting("Alice"), "Good morning, Alice!");
    }
}
