-- Table: depts (id, name)
-- Table: emps (name, dept_id)

-- SQLite does not support FULL OUTER JOIN.
-- You must emulate it to list ALL department names and ALL employee names, 
-- even if a department has no employees OR an employee has no department.
--
-- Hint: Combine a LEFT JOIN and another LEFT JOIN (with tables flipped) using UNION.
-- Write your query below:
