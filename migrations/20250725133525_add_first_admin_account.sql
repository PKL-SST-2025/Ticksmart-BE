-- migrations/YYYYMMDDHHMMSS_seed_first_admin/up.sql

-- Insert the first administrator into the 'admins' table.
-- This user is designated as a 'superadmin' to have full initial control.

INSERT INTO admins (
    email,
    username,
    password_hash,
    role,
    is_active
) VALUES (
    'admin@example.com',
    'admin',
    -- IMPORTANT: REPLACE THIS PLACEHOLDER HASH!
    -- This is NOT a real password. You must generate a secure hash for a password
    -- of your choice (e.g., 'password123') using your backend's hashing library
    -- (like Argon2 or bcrypt) and paste the resulting hash here.
    '$2a$12$tepsCMrHjer25tqZwjW5sOyQFNnLylYZrmobeRBw.eVs3J7s/Glvq', -- PAssowrd = placeholder
    'superadmin',
    true
);