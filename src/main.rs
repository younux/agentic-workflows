// use std::env;

fn main() {
    // Ask for user's name and get personalized greeting
    let name = sample_app::get_user_name();
    let greeting = sample_app::get_greeting(&name);
    println!("{greeting}");
}

// /// Unused function
// fn unused_function() {
//     dbg!("I am an unused function");
// }
