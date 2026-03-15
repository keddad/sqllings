SELECT name, gpa FROM students WHERE gpa > (SELECT AVG(gpa) FROM students);
