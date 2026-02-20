-- Add location/address fields to users table (if not already present)
ALTER TABLE users ADD COLUMN IF NOT EXISTS address VARCHAR(255);
ALTER TABLE users ADD COLUMN IF NOT EXISTS city VARCHAR(100);
ALTER TABLE users ADD COLUMN IF NOT EXISTS state VARCHAR(100);
ALTER TABLE users ADD COLUMN IF NOT EXISTS country VARCHAR(100);
ALTER TABLE users ADD COLUMN IF NOT EXISTS postal_code VARCHAR(20);
ALTER TABLE users ADD COLUMN IF NOT EXISTS latitude DECIMAL(10, 8);
ALTER TABLE users ADD COLUMN IF NOT EXISTS longitude DECIMAL(11, 8);
ALTER TABLE users ADD COLUMN IF NOT EXISTS bio TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS profile_image_url VARCHAR(500);
ALTER TABLE users ADD COLUMN IF NOT EXISTS is_verified BOOLEAN DEFAULT FALSE;

-- Create indexes for search
CREATE INDEX IF NOT EXISTS idx_users_role ON users(role);
CREATE INDEX IF NOT EXISTS idx_users_city ON users(city);
CREATE INDEX IF NOT EXISTS idx_users_is_verified ON users(is_verified);
CREATE INDEX IF NOT EXISTS idx_users_name ON users(name);

-- Create full-text search index on doctor names and specialties
CREATE INDEX IF NOT EXISTS idx_doctor_search ON users USING GIN(
    to_tsvector('english', COALESCE(name, '') || ' ' || COALESCE(bio, ''))
) WHERE role = 'doctor' OR role = 'physician';

-- Create index for doctor specialties search
CREATE INDEX IF NOT EXISTS idx_specialty_search ON doctor_specialties(specialty);

-- Add search favorites table
CREATE TABLE IF NOT EXISTS favorite_doctors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    patient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    doctor_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE(patient_id, doctor_id)
);

CREATE INDEX IF NOT EXISTS idx_favorite_doctors_patient ON favorite_doctors(patient_id);
CREATE INDEX IF NOT EXISTS idx_favorite_doctors_doctor ON favorite_doctors(doctor_id);

-- Add search history
CREATE TABLE IF NOT EXISTS doctor_search_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    search_query VARCHAR(255),
    filters JSONB,
    results_count INT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_search_history_user ON doctor_search_history(user_id);
CREATE INDEX IF NOT EXISTS idx_search_history_created_at ON doctor_search_history(created_at);
