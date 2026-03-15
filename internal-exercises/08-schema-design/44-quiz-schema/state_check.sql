SELECT 
    (SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('authors', 'books')) AS table_count,
    (SELECT count(*) FROM sqlite_master WHERE type='index' AND name='idx_book_title') AS index_exists;
