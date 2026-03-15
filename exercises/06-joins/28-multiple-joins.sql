-- Table: customers
-- Columns: id (INTEGER), name (TEXT), city (TEXT)
-- Table: orders
-- Columns: id (INTEGER), customer_id (INTEGER), order_date (TEXT)
-- Table: order_items
-- Columns: id (INTEGER), order_id (INTEGER), product_name (TEXT), price (REAL)

-- SELECT the 'name' of the customer and the 'product_name' they ordered.
-- You'll need to join 'customers' to 'orders', and then 'orders' to 'order_items'.
-- Write your query below:
