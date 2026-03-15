CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    age INTEGER NOT NULL,
    city TEXT NOT NULL,
    join_date TEXT NOT NULL -- SQLite stores dates as strings
);

INSERT INTO users (name, age, city, join_date) VALUES
('Alice Smith', 25, 'New York', '2023-01-15'),
('Bob Johnson', 30, 'Los Angeles', '2022-11-20'),
('Charlie Brown', 35, 'Chicago', '2023-03-10'),
('David Wilson', 25, 'New York', '2021-05-05'),
('Eve Davis', 40, 'Los Angeles', '2023-02-12'),
('Frank Miller', 22, 'Seattle', '2020-09-30'),
('Grace Lee', 28, 'Seattle', '2022-04-18');
