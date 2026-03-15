CREATE TABLE depts (id INTEGER, name TEXT);
CREATE TABLE emps (name TEXT, dept_id INTEGER);

INSERT INTO depts VALUES (1, 'Engineering'), (2, 'Sales'), (3, 'Marketing');
INSERT INTO emps VALUES ('Alice', 1), ('Bob', 2), ('Charlie', 4); -- Charlie is in non-existent dept 4
