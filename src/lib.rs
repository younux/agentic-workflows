use std::io::{self, Read};

/// Asks for and returns the user's name.
/// 
/// # Examples
/// 
/// ```
/// // In a real application, this would read from stdin
/// // This example is for documentation purposes only
/// let name = "Alice\n";
/// assert_eq!("Alice", name.trim());
/// ```
pub fn get_user_name() -> String {
    get_user_name_from_input(&mut io::stdin())
}

// Helper function that allows testing with a mock input
fn get_user_name_from_input<R: Read>(input: &mut R) -> String {
    let mut name = String::new();
    println!("What is your name?");

    input.read_to_string(&mut name).expect("Failed to read input");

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
    
    #[test]
    fn test_get_user_name_from_input() {
        let mut mock_input = "Bob\n".as_bytes();
        let result = get_user_name_from_input(&mut mock_input);
        assert_eq!(result, "Bob");
    }
}
