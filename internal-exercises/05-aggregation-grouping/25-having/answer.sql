SELECT category, COUNT(*) AS sales_count FROM sales GROUP BY category HAVING sales_count > 3;
