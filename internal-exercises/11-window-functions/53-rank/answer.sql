SELECT 
    employee_name, 
    amount, 
    RANK() OVER (ORDER BY amount DESC) AS sale_rank
FROM sales;
