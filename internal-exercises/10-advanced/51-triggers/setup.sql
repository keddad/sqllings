CREATE TABLE audit_logs (
    emp_id INTEGER,
    old_salary REAL,
    new_salary REAL,
    changed_at TEXT DEFAULT (datetime('now'))
);
