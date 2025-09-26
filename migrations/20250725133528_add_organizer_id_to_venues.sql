-- migrations/YYYYMMDDHHMMSS_add_organizer_to_venues/up.sql
-- Add the organizer_id column to the venues table to track ownership.
ALTER TABLE venues
ADD COLUMN organizer_id INT REFERENCES users(id) ON DELETE CASCADE;

-- We add NOT NULL separately so we can populate existing rows first if needed.
-- For a new setup, you can combine this.
ALTER TABLE venues
ALTER COLUMN organizer_id SET NOT NULL;

-- Add an index for performance, to quickly find all venues for an organizer.
CREATE INDEX idx_venues_organizer_id ON venues(organizer_id);

