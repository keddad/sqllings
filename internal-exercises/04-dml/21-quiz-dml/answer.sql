INSERT INTO employees (name, role, salary, active) VALUES ('Frank Miller', 'Manager', 90000.0, 1);
UPDATE employees SET salary = 75000.0 WHERE salary < 75000.0;
DELETE FROM employees WHERE role = 'Engineer' AND active = 0;
DELETE FROM logs;
