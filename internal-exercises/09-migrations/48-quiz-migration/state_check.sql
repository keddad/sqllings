SELECT 
  users.name,
  users.email,
  posts.content
FROM users
JOIN posts ON users.id = posts.user_id
ORDER BY users.email, posts.content;
