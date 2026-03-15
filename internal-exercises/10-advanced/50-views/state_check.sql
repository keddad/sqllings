SELECT 
    (SELECT count(*) FROM sqlite_master WHERE type='view' AND name='v_employee_report') AS view_exists,
    employee_name, department_name, salary 
FROM v_employee_report 
WHERE employee_name = 'Alice';
