CREATE TABLE products (id INTEGER PRIMARY KEY, name TEXT, stock INTEGER);
CREATE TABLE inventory_log (product_id INTEGER, change_amount INTEGER, timestamp TEXT DEFAULT (datetime('now')));

CREATE TRIGGER trig_log_stock_change
AFTER UPDATE OF stock ON products
BEGIN
    INSERT INTO inventory_log (product_id, change_amount)
    VALUES (NEW.id, NEW.stock - OLD.stock);
END;

INSERT INTO products (name, stock) VALUES ('Laptop', 10);
UPDATE products SET stock = 15 WHERE name = 'Laptop';
