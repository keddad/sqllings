SELECT 
    (SELECT count(*) FROM pragma_table_info('users') WHERE "notnull" = 1) AS not_null_count,
    (SELECT count(*) FROM pragma_table_info('users') WHERE pk = 1) AS pk_count,
    (SELECT count(*) FROM pragma_index_list('users') WHERE "unique" = 1) AS unique_count;
