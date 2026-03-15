SELECT 
  (SELECT COUNT(*) FROM employees) AS emp_count,
  (SELECT COUNT(*) FROM logs) AS log_count,
  (SELECT MIN(salary) FROM employees) AS min_salary;
