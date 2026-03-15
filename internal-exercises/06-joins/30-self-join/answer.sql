SELECT e.name AS employee, m.name AS manager 
FROM employees e 
JOIN employees m ON e.manager_id = m.id;
