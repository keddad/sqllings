CREATE TABLE employees (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    company_name TEXT NOT NULL
);

INSERT INTO employees (name, company_name) VALUES 
('Alice', 'Google'), 
('Bob', 'Apple'), 
('Charlie', 'google '), -- Note the lowercase and trailing space
('David', ' APPLE'); -- Note the leading space
