SELECT 
  customers.name, 
  SUM(order_items.price) AS total_spent 
FROM customers 
LEFT JOIN orders ON customers.id = orders.customer_id 
LEFT JOIN order_items ON orders.id = order_items.order_id 
GROUP BY customers.name 
ORDER BY total_spent DESC;
