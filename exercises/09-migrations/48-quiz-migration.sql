-- Table: raw_data (user_name, email, post_content)

-- QUIZ: Database Migrations (ADVANCED)
-- 1. Create table 'users' (id INTEGER PRIMARY KEY, name TEXT, email TEXT).
-- 2. Create table 'posts' (id INTEGER PRIMARY KEY, user_id INTEGER, content TEXT, FOREIGN KEY(user_id) REFERENCES users(id)).
-- 3. Migrate unique users from 'raw_data'. Note: 'user_name' is NOT unique, but 'email' is.
-- 4. Migrate posts, linking them to the correct user IDs by joining on the unique identifiers.
-- Write your queries below (separated by semicolons):
