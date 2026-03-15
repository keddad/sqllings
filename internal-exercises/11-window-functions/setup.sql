CREATE TABLE sales (
    id INTEGER PRIMARY KEY,
    employee_name TEXT NOT NULL,
    department TEXT NOT NULL,
    amount REAL NOT NULL,
    sale_date TEXT NOT NULL
);

INSERT INTO sales (employee_name, department, amount, sale_date) VALUES
('Alice', 'Software', 1500.0, '2023-01-01'),
('Bob', 'Software', 1200.0, '2023-01-02'),
('Charlie', 'Sales', 2000.0, '2023-01-03'),
('Alice', 'Software', 1800.0, '2023-01-04'),
('David', 'Sales', 1500.0, '2023-01-05'),
('Bob', 'Software', 1200.0, '2023-01-06'),
('Charlie', 'Sales', 2500.0, '2023-01-07');
