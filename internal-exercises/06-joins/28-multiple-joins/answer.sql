SELECT 
  customers.name, 
  order_items.product_name 
FROM customers 
JOIN orders ON customers.id = orders.customer_id 
JOIN order_items ON orders.id = order_items.order_id;
