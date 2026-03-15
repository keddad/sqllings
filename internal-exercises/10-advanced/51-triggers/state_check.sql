-- We'll perform an update and check the logs
UPDATE employees SET salary = 110000 WHERE name = 'Alice';
SELECT emp_id, old_salary, new_salary FROM audit_logs;
