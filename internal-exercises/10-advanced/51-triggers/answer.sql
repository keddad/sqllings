CREATE TRIGGER trig_audit_salary
AFTER UPDATE OF salary ON employees
BEGIN
    INSERT INTO audit_logs (emp_id, old_salary, new_salary)
    VALUES (OLD.id, OLD.salary, NEW.salary);
END;
