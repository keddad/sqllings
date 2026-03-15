-- Table: departments (id, name)
-- Table: employees (id, dept_id, name, salary)

-- Task: Identify "High Paying" departments.
-- 1. Use a CTE named 'dept_avgs' to calculate the average salary for each department.
--    Columns should be: dept_id, avg_salary.
-- 2. In your main query, select the department 'name' from the 'departments' table.
-- 3. Filter to only show departments where their 'avg_salary' is GREATER than the overall average salary of the entire company.
-- Write your query below:
