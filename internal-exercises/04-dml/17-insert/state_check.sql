-- Check that the specific record exists AND that the total count increased by exactly 1
SELECT 
  (SELECT COUNT(*) FROM employees) AS total_count,
  name, role, salary 
FROM employees 
WHERE name = 'Eve Davis';
