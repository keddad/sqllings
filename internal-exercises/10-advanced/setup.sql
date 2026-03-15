CREATE TABLE departments (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE employees (
    id INTEGER PRIMARY KEY,
    dept_id INTEGER,
    name TEXT NOT NULL,
    salary REAL NOT NULL,
    updated_at TEXT DEFAULT (datetime('now')),
    FOREIGN KEY (dept_id) REFERENCES departments(id)
);

INSERT INTO departments (id, name) VALUES (1, 'Engineering'), (2, 'Sales'), (3, 'HR');

INSERT INTO employees (name, dept_id, salary) VALUES
('Alice', 1, 100000),
('Bob', 1, 90000),
('Charlie', 2, 80000),
('David', 2, 70000),
('Eve', 3, 60000);
