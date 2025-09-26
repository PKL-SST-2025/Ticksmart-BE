-- migrations/YYYYMMDDHHMMSS_add_stripe_customer_id_to_users/down.sql
ALTER TABLE users
DROP COLUMN IF EXISTS stripe_customer_id;

-- migrations/YYYYMMDDHHMMSS_add_stripe_customer_id_to_users/up.sql
ALTER TABLE users
ADD COLUMN stripe_customer_id VARCHAR(255) UNIQUE;

