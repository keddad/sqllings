SELECT 
    sale_date,
    employee_name, 
    amount, 
    LAG(amount) OVER (ORDER BY sale_date ASC) AS prev_amount
FROM sales;
