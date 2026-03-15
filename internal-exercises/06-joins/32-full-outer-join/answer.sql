SELECT depts.name AS dept, emps.name AS emp
FROM depts LEFT JOIN emps ON depts.id = emps.dept_id
UNION
SELECT depts.name AS dept, emps.name AS emp
FROM emps LEFT JOIN depts ON emps.dept_id = depts.id;
