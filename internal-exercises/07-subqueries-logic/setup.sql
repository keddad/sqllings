CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    gpa REAL
);

CREATE TABLE courses (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    credits INTEGER NOT NULL
);

CREATE TABLE enrollments (
    student_id INTEGER,
    course_id INTEGER,
    grade TEXT, -- A, B, C, D, F
    FOREIGN KEY (student_id) REFERENCES students(id),
    FOREIGN KEY (course_id) REFERENCES courses(id)
);

INSERT INTO students (id, name, gpa) VALUES
(1, 'Alice', 3.8),
(2, 'Bob', 2.5),
(3, 'Charlie', 3.9),
(4, 'David', 3.2),
(5, 'Eve', 2.8);

INSERT INTO courses (id, title, credits) VALUES
(101, 'Computer Science', 4),
(102, 'Mathematics', 3),
(103, 'History', 3);

INSERT INTO enrollments (student_id, course_id, grade) VALUES
(1, 101, 'A'), (1, 102, 'A'),
(2, 101, 'C'),
(3, 101, 'A'), (3, 102, 'B'), (3, 103, 'A'),
(4, 102, 'B'), (4, 103, 'C');
-- Eve (5) is not enrolled in any courses
