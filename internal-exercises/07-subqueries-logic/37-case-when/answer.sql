SELECT name, gpa,
CASE 
    WHEN gpa >= 3.9 THEN 'Summa Cum Laude'
    WHEN gpa >= 3.7 THEN 'Magna Cum Laude'
    ELSE 'None'
END AS honor_roll
FROM students;
