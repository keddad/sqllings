CREATE TABLE employees (
    id INTEGER PRIMARY KEY,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    email TEXT, -- Some will be NULL
    department TEXT NOT NULL,
    hire_date TEXT NOT NULL -- Format: 'YYYY-MM-DD'
);

INSERT INTO employees (first_name, last_name, email, department, hire_date) VALUES
('John', 'Doe', 'john.doe@example.com', 'Engineering', '2023-01-15'),
('Jane', 'Smith', NULL, 'Engineering', '2022-11-20'),
('Michael', 'Brown', 'michael@company.org', 'Marketing', '2023-03-10'),
('Sarah', 'Wilson', NULL, 'Sales', '2021-05-05'),
('  Tom ', 'Hardy ', 'tom@hardy.com', 'Marketing', '2023-02-12'),
('Anna', 'Lee', 'anna.lee@example.com', 'HR', '2020-09-30');
