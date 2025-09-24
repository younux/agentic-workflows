fn main() {
    // Get user's name from environment variable or by asking for input
    let name = sample_app::get_user_name();
    let greeting = sample_app::get_greeting(&name);
    println!("{greeting}");
}

// /// Unused function
// fn unused_function() {
//     dbg!("I am an unused function");
// }
