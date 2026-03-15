CREATE TABLE products (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT,
    price REAL NOT NULL,
    stock INTEGER NOT NULL
);

INSERT INTO products (name, category, price, stock) VALUES
('Laptop', 'Electronics', 999.99, 50),
('Smartphone', 'Electronics', 699.00, 100),
('Coffee Maker', 'Appliances', 49.50, 20),
('Desk Chair', 'Furniture', 150.00, 10),
('Water Bottle', 'Accessories', 12.00, 200);
