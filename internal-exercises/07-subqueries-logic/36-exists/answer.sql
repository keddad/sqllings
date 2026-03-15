SELECT name FROM students WHERE NOT EXISTS (
    SELECT 1 FROM enrollments WHERE enrollments.student_id = students.id
);
