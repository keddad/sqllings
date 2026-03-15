SELECT 
    employee_name, 
    amount, 
    sale_date,
    ROW_NUMBER() OVER (ORDER BY sale_date ASC) AS sale_order
FROM sales;
