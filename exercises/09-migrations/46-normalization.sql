-- Table: employees (id, name, company_name)

-- Task: Normalize and CLEAN the data.
-- 1. Create a table named 'companies' with:
--    - id: INTEGER, PRIMARY KEY
--    - name: TEXT, NOT NULL, UNIQUE
-- 2. Populate the 'companies' table with unique company names from 'employees'.
-- IMPORTANT: The source data is messy (mixed case, extra spaces). 
-- You must ensure that 'Apple', ' APPLE', 'Google', and 'google ' result in only TWO clean, uppercase records: 'APPLE' and 'GOOGLE'.
-- Write your queries below (separated by semicolons):
