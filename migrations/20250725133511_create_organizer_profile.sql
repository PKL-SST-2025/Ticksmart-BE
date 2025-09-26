-- migrations/YYYYMMDDHHMMSS_create_organizer_profiles/up.sql

DROP TABLE IF EXISTS organizer_profiles;

-- This table stores extra information ONLY for users with the 'organizer' role.
CREATE TABLE organizer_profiles (
    -- This is a one-to-one relationship with the users table.
    -- The user_id is both the primary key and the foreign key.
    user_id INT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,

    -- Core Organizer Information
    company_name VARCHAR(255),
    contact_phone VARCHAR(50),
    website_url VARCHAR(255),
    
    -- Stripe Onboarding Information
    business_type VARCHAR(100), -- e.g., 'company', 'individual'
    tax_id VARCHAR(255),
    mcc VARCHAR(10), -- Merchant Category Code, e.g., '7922'

    -- Stripe Representative Information
    representative_first_name VARCHAR(255),
    representative_last_name VARCHAR(255),
    representative_dob DATE, -- Store Date of Birth as a DATE type for correctness

    -- Stripe Connect Account ID
    -- It's nullable because a profile can exist before onboarding is complete.
    -- It MUST be UNIQUE as each organizer has only one Stripe account.
    stripe_account_id VARCHAR(255) UNIQUE,

    -- Metadata
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_updated TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_organizer_profiles_stripe_account_id ON organizer_profiles(stripe_account_id);

-- Optional: Create a trigger to automatically update 'last_updated'
-- This reuses the function created in the very first migration.
CREATE TRIGGER set_timestamp
BEFORE UPDATE ON organizer_profiles
FOR EACH ROW
EXECUTE PROCEDURE update_last_updated_column();