/// A convenience macro to request user input from the terminal.
///
/// This macro handles the `stdout` flushing and input reading process,
/// allowing for a more concise syntax when requesting data from the user.
/// It returns the input as a cleaned `String`.
///
/// # Usage
/// ```rust
/// // Requesting input with a prompt
/// let name = input!("Enter your name: ");
///
/// // Requesting input without a prompt
/// let generic_input = input!();
/// ```
#[macro_export]
macro_rules! input{
    // Allows calling input!() with a custom message.
    ($msg:expr) => {{
        use std::io::{
            stdin,
            stdout,
            Write
        };

        print!($msg);
        let _ = stdout().flush();
        let mut value = String::new();
        stdin().read_line(&mut value).expect("Unexpected error reading value");
        value.trim().to_string()
    }};

    // Allow calling input!() with no arguments
    () => {
        input!("");
    };
}