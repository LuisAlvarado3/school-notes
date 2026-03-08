use crate::input;
use crate::students::group::Group;
use std::process::Command;

/// Returns the list of available actions for the main menu.
fn get_options() -> Vec<String> {
    vec![
        String::from("View Students"),
        String::from("Create Student"),
        String::from("Create Students"),
        String::from("Edit Student info"),
        String::from("Delete Student"),
        String::from("Exit"),
    ]
}

/// Initializes the application and starts the main event loop.
pub fn start() {
    let mut group = Group::new();
    main_loop_app(&mut group);
}

/// Manages the primary application lifecycle and user input handling.
/// 
/// This loop maintains the state of the `Group`, clears the screen 
/// between actions, and executes the corresponding operations.
fn main_loop_app(group: &mut Group) {
    loop {
        clear_screen();
        let options = get_options();
        display_main_menu(&options);
        let option = input!("Enter Option >>> ");

        match option.as_str() {
            "1" => group.show_students(),
            "2" => group.create_student(),
            "3" => group.create_students(),
            "4" => group.update_student(),
            "5" => group.delete_student(),
            "6" => {
                break;
            }
            "" => continue,
            _ => {
                println!("Invalid Option!!!")
            }
        }

        input!("Press enter to continue...");
    }
}

/// Renders the main menu to the terminal with dynamic border formatting.
/// 
/// Calculates the menu width based on the longest string in the options list.
fn display_main_menu(options: &Vec<String>) {
    let mut the_largest_string_size = 0;
    for opt in options {
        if opt.len() > the_largest_string_size {
            the_largest_string_size = opt.len();
        }
    }

    let border_decoration = "*".repeat(the_largest_string_size) + "**************";
    println!("{border_decoration}");
    println!("**  MENU ");
    println!("{border_decoration}");
    for index in 0..options.len() {
        println!("**  {}) {}", index + 1, options[index]);
    }
    println!("{border_decoration}");
}

/// Clears the terminal screen using system-specific commands.
/// 
/// Attempts to execute `cls` (Windows) and falls back to `clear` (Linux/macOS).
fn clear_screen() {
    Command::new("cls")
        .status()
        .or_else(|_| std::process::Command::new("clear").status())
        .unwrap();
}
