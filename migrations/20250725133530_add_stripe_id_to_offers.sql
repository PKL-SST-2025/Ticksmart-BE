-- migrations/YYYYMMDDHHMMSS_add_stripe_ids_to_offers/up.sql
ALTER TABLE offers
ADD COLUMN stripe_product_id VARCHAR(255),
ADD COLUMN stripe_price_id VARCHAR(255);

-- Add unique constraints to ensure data integrity
ALTER TABLE offers
ADD CONSTRAINT unique_stripe_product_id UNIQUE (stripe_product_id),
ADD CONSTRAINT unique_stripe_price_id UNIQUE (stripe_price_id);
