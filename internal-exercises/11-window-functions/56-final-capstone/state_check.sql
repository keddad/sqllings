SELECT 
    (SELECT stock FROM products WHERE name='Laptop') AS current_stock,
    (SELECT change_amount FROM inventory_log LIMIT 1) AS logged_change;
