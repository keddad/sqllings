SELECT 
  TRIM(first_name) || ' ' || TRIM(last_name) AS full_name,
  COALESCE(email, 'INTERNAL') AS contact,
  strftime('%Y-%m', hire_date) AS hire_month
FROM employees
ORDER BY hire_month ASC;
