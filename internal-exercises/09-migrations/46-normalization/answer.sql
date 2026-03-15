CREATE TABLE companies (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);
INSERT INTO companies (name) SELECT DISTINCT UPPER(TRIM(company_name)) FROM employees;
