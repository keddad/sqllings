SELECT name, "unique" FROM pragma_index_list('users') WHERE name = 'idx_users_email';
