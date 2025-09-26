-- migrations/YYYYMMDDHHMMSS_add_organizer_to_attractions/up.sql
-- Add the organizer_id column to the attractions table to track ownership.
ALTER TABLE attractions
ADD COLUMN organizer_id INT REFERENCES users(id) ON DELETE SET NULL;

-- For new setups, you might want this to be NOT NULL.
-- Making it nullable is safer for existing data.
-- If you want it to be required:
-- ALTER TABLE attractions ALTER COLUMN organizer_id SET NOT NULL;

-- Add an index for performance.
CREATE INDEX idx_attractions_organizer_id ON attractions(organizer_id);
