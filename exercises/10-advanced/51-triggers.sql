-- Table: employees (id, name, salary)
-- Table: audit_logs (emp_id, old_salary, new_salary, changed_at)

-- Task: Create a TRIGGER named 'trig_audit_salary'.
-- 1. The trigger should fire AFTER an UPDATE on the 'salary' column of the 'employees' table.
-- 2. It should INSERT a row into 'audit_logs' with:
--    - emp_id: The ID of the employee being updated.
--    - old_salary: The salary BEFORE the update.
--    - new_salary: The salary AFTER the update.
-- Write your query below:
