SELECT category, SUM(quantity) AS total_quantity FROM sales GROUP BY category ORDER BY total_quantity DESC;
