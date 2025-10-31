-- Add S3 settings table if it doesn't exist
CREATE TABLE IF NOT EXISTS s3_settings (
    id SERIAL PRIMARY KEY,
    access_key VARCHAR(255) NOT NULL,
    secret_key VARCHAR(255) NOT NULL,
    bucket_name VARCHAR(255) NOT NULL,
    region VARCHAR(100) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Create indexes for better performance
CREATE INDEX IF NOT EXISTS idx_s3_settings_id ON s3_settings(id);

-- Create a function to update the updated_at column
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Drop trigger if exists and create new one for s3_settings updated_at
DROP TRIGGER IF EXISTS update_s3_settings_updated_at ON s3_settings;
CREATE TRIGGER update_s3_settings_updated_at BEFORE UPDATE ON s3_settings
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();