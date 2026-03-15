SELECT name FROM students WHERE id IN (
    SELECT student_id FROM enrollments WHERE course_id = (
        SELECT id FROM courses WHERE title = 'Computer Science'
    )
);
