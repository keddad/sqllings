-- Table: orders (id, order_date)
-- Table: order_items (id, order_id, product_name, price)

-- Task: Improve report performance by denormalizing total amounts.
-- 1. ALTER the 'orders' table to add a REAL column named 'total_amount' with a DEFAULT of 0.0.
-- 2. UPDATE the 'orders' table to set 'total_amount' to the SUM of all related item prices from 'order_items'.
-- Write your queries below (separated by semicolons):
