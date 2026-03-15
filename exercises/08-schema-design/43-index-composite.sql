-- Table: employees (id, first_name, last_name)

-- Task: The following query is running slowly because it performs a full table scan:
-- SELECT * FROM employees WHERE last_name = 'Doe' AND first_name = 'John';

-- Create a SINGLE index named 'idx_emp_name' that makes this specific search as fast as possible.
-- Think about which column(s) should be in the index and in what order.
-- Write your query below:
