CREATE TABLE raw_data (
    user_name TEXT,
    email TEXT,
    post_content TEXT
);

INSERT INTO raw_data VALUES 
('alice', 'alice@work.com', 'Working hard'),
('bob', 'bob@home.com', 'SQL is cool'),
('alice', 'alice@personal.com', 'Party time!'), -- Same name, different email
('alice', 'alice@work.com', 'Coffee break'); -- Same user as first row
