SELECT first_name, last_name, COALESCE(email, 'no-email@example.com') AS contact_email FROM employees;
