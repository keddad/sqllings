SELECT 
    title, 
    COUNT(enrollments.student_id) AS student_count,
    CASE 
        WHEN COUNT(enrollments.student_id) >= 3 THEN 'High'
        WHEN COUNT(enrollments.student_id) >= 2 THEN 'Medium'
        ELSE 'Low'
    END AS popularity
FROM courses
LEFT JOIN enrollments ON courses.id = enrollments.course_id
GROUP BY title
ORDER BY student_count DESC, title ASC;
