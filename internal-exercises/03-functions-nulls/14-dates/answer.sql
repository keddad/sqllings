SELECT first_name, last_name, strftime('%Y', hire_date) AS hire_year FROM employees WHERE hire_year = '2023';
