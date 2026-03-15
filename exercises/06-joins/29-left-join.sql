-- Table: customers
-- Columns: id (INTEGER), name (TEXT), city (TEXT)
-- Table: orders
-- Columns: id (INTEGER), customer_id (INTEGER), order_date (TEXT)

-- SELECT 'name' from customers and their order 'id'.
-- Use a LEFT JOIN so that customers with NO orders (like David) are still included in the result.
-- Write your query below:
