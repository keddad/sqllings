-- Table: sales (id, employee_name, department, amount, sale_date)

-- Task: Compare each sale with the PREVIOUS sale amount.
-- SELECT:
--   1. sale_date
--   2. employee_name
--   3. amount
--   4. A new column 'prev_amount' using LAG() over the amount, ordered by 'sale_date' ASC.
-- Write your query below:
