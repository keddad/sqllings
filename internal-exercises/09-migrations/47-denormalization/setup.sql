CREATE TABLE orders (
    id INTEGER PRIMARY KEY,
    order_date TEXT NOT NULL
);

CREATE TABLE order_items (
    id INTEGER PRIMARY KEY,
    order_id INTEGER NOT NULL,
    product_name TEXT NOT NULL,
    price REAL NOT NULL,
    FOREIGN KEY (order_id) REFERENCES orders(id)
);

INSERT INTO orders (id, order_date) VALUES (1, '2023-10-01'), (2, '2023-10-02');
INSERT INTO order_items (order_id, product_name, price) VALUES 
(1, 'Laptop', 1000.0), (1, 'Mouse', 50.0),
(2, 'Phone', 500.0);
