WITH dept_avgs AS (
    SELECT dept_id, AVG(salary) AS avg_salary
    FROM employees
    GROUP BY dept_id
)
SELECT d.name
FROM departments d
JOIN dept_avgs da ON d.id = da.dept_id
WHERE da.avg_salary > (SELECT AVG(salary) FROM employees);
