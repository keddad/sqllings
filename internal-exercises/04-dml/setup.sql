CREATE TABLE employees (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    role TEXT NOT NULL,
    salary REAL NOT NULL,
    active INTEGER DEFAULT 1
);

INSERT INTO employees (name, role, salary, active) VALUES
('Alice Smith', 'Engineer', 80000.0, 1),
('Bob Johnson', 'Manager', 95000.0, 1),
('Charlie Brown', 'Designer', 70000.0, 1),
('David Wilson', 'Engineer', 82000.0, 0);

CREATE TABLE logs (
    id INTEGER PRIMARY KEY,
    message TEXT NOT NULL,
    severity TEXT NOT NULL
);

INSERT INTO logs (message, severity) VALUES
('System started', 'INFO'),
('User login failed', 'WARNING'),
('Database connection lost', 'ERROR');
