ALTER TABLE orders ADD COLUMN total_amount REAL DEFAULT 0.0;
UPDATE orders SET total_amount = (
    SELECT SUM(price) FROM order_items WHERE order_items.order_id = orders.id
);
