SELECT 
    department,
    employee_name, 
    amount, 
    RANK() OVER (PARTITION BY department ORDER BY amount DESC) AS dept_rank
FROM sales
ORDER BY department, dept_rank;
