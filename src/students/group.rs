use crate::input;
use crate::students::student::Student;


/// Manages a collection of students and their associated data.
/// 
/// This struct acts as a controller, handling creation, retrieval,
/// updates, and deletion of `Student` records.
/// 
/// # Example
/// ```rust
/// let mut my_group = Group::new();
/// my_group.create_student();
/// my_group.show_students();
/// ```
pub struct Group {
    students: Vec<Student>,
    most_recent_id: usize,
}

impl Group {
    /// Creates a new, empty instance of `Group`.
    pub fn new() -> Self {
        Self {
            students: Vec::new(),
            most_recent_id: 0usize,
        }
    }

    /// Prints all students currently in the group to the terminal.
    pub fn show_students(&self) {
        for student in &self.students {
            println!(
                "{}: {} --- {}",
                student.id(),
                student.name(),
                student.note()
            );
        }
    }

    /// Prompts the user to create multiple students.
    /// 
    /// Each student is assigned a unique, auto-incrementing ID.
    pub fn create_students(&mut self) {
        let students_number = Self::request_number("How many students do you want to create?: ");

        for s in 1..students_number + 1 {
            let mut new_student = Student::new(s);
            new_student.create();

            new_student.set_id(self.most_recent_id + s);
            self.students.push(new_student);
        }

        self.most_recent_id += students_number;
    }


    /// Prompts the user to create a single student and adds it to the group.
    pub fn create_student(&mut self) {
        let mut student = Student::new(0usize);
        student.create();
        student.set_id(self.most_recent_id + 1);

        self.students.push(student);
        self.most_recent_id += 1;
    }

    /// Updates an existing student's information based on their ID.
    /// 
    /// If the provided name input is empty, the student's name remains unchanged.
    pub fn update_student(&mut self) {
        self.show_students();
        let student_id = Self::request_number("Provide the student Id: ");
        let student_index = self
            .students
            .iter()
            .position(|student| student.id() == student_id);
        match student_index {
            None => println!("We couldn't find the student provided!"),
            Some(index) => {
                let mut new_name = self.students[index].name();
                new_name = input!("Provide a name ( default: {new_name}): ");
                let new_note = self.students[index].request_new_note();
                self.students[index].update(new_name, new_note);
            }
        }
    }

    /// Deletes a student from the group using their ID.
    pub fn delete_student(&mut self) {
        self.show_students();
        let student_id = Self::request_number("Provide the student Id: ");
        let student_index = self
            .students
            .iter()
            .position(|student| student.id() == student_id);

        match student_index {
            None => println!("We couldn't find the student provided!"),
            Some(index) => {
                self.students.remove(index);
            }
        }
    }

    /// Helper method to request an integer value from the user via terminal.
    /// 
    /// Keeps prompting until a valid `usize` is provided.
    fn request_number(message: &str) -> usize {
        loop {
            let requested_quantity = input!("{message}");

            match requested_quantity.parse::<usize>() {
                Err(_) => println!("Prvide an integer!!!"),
                Ok(quantity) => {
                    return quantity;
                }
            }
        }
    }
}
