CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, email TEXT);
CREATE TABLE posts (id INTEGER PRIMARY KEY, user_id INTEGER, content TEXT, FOREIGN KEY(user_id) REFERENCES users(id));

INSERT INTO users (name, email) SELECT DISTINCT user_name, email FROM raw_data;
INSERT INTO posts (user_id, content) 
SELECT users.id, raw_data.post_content 
FROM raw_data 
JOIN users ON raw_data.email = users.email; -- Must join on email for correctness
