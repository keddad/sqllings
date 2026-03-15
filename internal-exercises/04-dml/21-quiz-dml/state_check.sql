-- Check every employee's final state and verify logs are empty
SELECT 
  name, role, salary, active,
  (SELECT COUNT(*) FROM logs) AS logs_remaining
FROM employees 
ORDER BY name;
