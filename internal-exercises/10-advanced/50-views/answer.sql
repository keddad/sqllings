CREATE VIEW v_employee_report AS
SELECT e.name AS employee_name, d.name AS department_name, e.salary
FROM employees e
JOIN departments d ON e.dept_id = d.id;
