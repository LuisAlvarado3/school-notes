use crate::input;

/// Student data model for manage a simple Student.
/// 
/// This struct provide methods to fill and manage the student's fields.
/// ```rust
/// let mut student = Student::new();
/// student.create();
/// 
/// println!("{}: {}", student.name(), student.note() );
/// ```
#[derive(Debug, Clone)]
pub struct Student {
    id: usize,
    name: String,
    note: f32,
}

impl Student {
    /// Creates a new instance of `Student` with default (minimal) values.
    pub fn new(id: usize) -> Self {
        Self {
            id,
            name: String::new(),
            note: 0f32,
        }
    }

    /// Sets the student ID.
    pub fn set_id(&mut self, id: usize) {
        self.id = id;
    }

    /// Updates student information.
    /// 
    /// If the provided `name` is empty, the existing name is preserved.
    pub fn update(&mut self, name: String, note: f32) {
        if !name.is_empty() {
            self.name = name;
        }
        self.note = note;
    }

    /// Prompts the user to input the student's name and grade via the terminal.
    pub fn create(&mut self) {
        let id = if self.id == 0usize {
            String::new()
        } else {
            format!("{}. ", self.id)
        };

        self.name = input!("{id}Provide a Name: ");
        self.note = self.request_new_note();
    }

    /// Requests a grade from the terminal.
    /// 
    /// Continuously prompts the user until a valid `f32` grade between 0 and 10 is provided.
    /// If the input is empty, the current grade is returned.
    pub fn request_new_note(&mut self) -> f32 {
        loop {
            let default_note = self.note;
            let requested_note = input!("Note (0-10) (default: {default_note}): ");

            if &requested_note == "" {
                return self.note;
            }

            match requested_note.parse::<f32>() {
                Err(_) => continue,
                Ok(dec_note) => {
                    if dec_note <= 10f32 && dec_note >= 0f32 {
                        return dec_note;
                    }
                    println!("Provide a valid calification (0-10)");
                    continue;
                }
            }
        }
    }

    /// Returns a student Id.
    pub fn id(&self) -> usize {
        self.id
    }

    /// Returns the student's name.
    pub fn name(&self) -> String {
        self.name.clone()
    }

    /// Returns the student's grade (note).
    pub fn note(&self) -> f32 {
        self.note
    }
}
