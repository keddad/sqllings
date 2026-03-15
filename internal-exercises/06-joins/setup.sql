CREATE TABLE customers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    city TEXT NOT NULL
);

CREATE TABLE orders (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL,
    order_date TEXT NOT NULL,
    FOREIGN KEY (customer_id) REFERENCES customers(id)
);

CREATE TABLE order_items (
    id INTEGER PRIMARY KEY,
    order_id INTEGER NOT NULL,
    product_name TEXT NOT NULL,
    price REAL NOT NULL,
    FOREIGN KEY (order_id) REFERENCES orders(id)
);

INSERT INTO customers (id, name, city) VALUES
(1, 'Alice Smith', 'New York'),
(2, 'Bob Johnson', 'Los Angeles'),
(3, 'Charlie Brown', 'Chicago'),
(4, 'David Wilson', 'Miami');

INSERT INTO orders (id, customer_id, order_date) VALUES
(101, 1, '2023-10-01'),
(102, 1, '2023-10-05'),
(103, 2, '2023-10-10'),
(104, 3, '2023-10-12'); -- David (4) has no orders

INSERT INTO order_items (order_id, product_name, price) VALUES
(101, 'Laptop', 1200.0),
(101, 'Mouse', 25.0),
(102, 'Keyboard', 75.0),
(103, 'Phone', 800.0),
(104, 'Headphones', 150.0);
