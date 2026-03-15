CREATE TABLE sales (
    id INTEGER PRIMARY KEY,
    product_name TEXT NOT NULL,
    category TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    price REAL NOT NULL,
    sale_date TEXT NOT NULL
);

INSERT INTO sales (product_name, category, quantity, price, sale_date) VALUES
('Laptop', 'Electronics', 1, 1000.0, '2023-10-01'),
('Mouse', 'Electronics', 5, 20.0, '2023-10-02'),
('Desk Chair', 'Furniture', 2, 150.0, '2023-10-02'),
('Smartphone', 'Electronics', 3, 700.0, '2023-10-03'),
('Laptop', 'Electronics', 1, 1000.0, '2023-10-03'),
('Monitor', 'Electronics', 2, 200.0, '2023-10-04'),
('Table', 'Furniture', 1, 300.0, '2023-10-05'),
('Pen', 'Office Supplies', 50, 1.0, '2023-10-05'),
('Mouse', 'Electronics', 2, 20.0, '2023-10-06');
