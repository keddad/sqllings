SELECT 
  category, 
  SUM(quantity * price) AS total_revenue, 
  SUM(quantity) AS total_units 
FROM sales 
GROUP BY category 
HAVING total_revenue > 100 
ORDER BY total_revenue DESC;
