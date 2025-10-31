-- Add SMTP settings table if it doesn't exist
CREATE TABLE IF NOT EXISTS smtp_settings (
    id SERIAL PRIMARY KEY,
    host VARCHAR(255) NOT NULL,
    port INTEGER NOT NULL,
    username VARCHAR(255) NOT NULL,
    password VARCHAR(255) NOT NULL,
    sender_name VARCHAR(255) NOT NULL,
    sender_email VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Add Email templates table if it doesn't exist
CREATE TABLE IF NOT EXISTS email_templates (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL UNIQUE,
    subject VARCHAR(255) NOT NULL,
    body TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Add SMS settings table if it doesn't exist
CREATE TABLE IF NOT EXISTS sms_settings (
    id SERIAL PRIMARY KEY,
    api_key VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Add Password resets table if it doesn't exist
CREATE TABLE IF NOT EXISTS password_resets (
    id SERIAL PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token VARCHAR(255) NOT NULL UNIQUE,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Create indexes for better performance if they don't exist
CREATE INDEX IF NOT EXISTS idx_smtp_settings_id ON smtp_settings(id);
CREATE INDEX IF NOT EXISTS idx_email_templates_name ON email_templates(name);
CREATE INDEX IF NOT EXISTS idx_sms_settings_id ON sms_settings(id);
CREATE INDEX IF NOT EXISTS idx_password_resets_token ON password_resets(token);
CREATE INDEX IF NOT EXISTS idx_password_resets_user_id ON password_resets(user_id);
CREATE INDEX IF NOT EXISTS idx_password_resets_expires_at ON password_resets(expires_at);

-- Insert default email templates if they don't exist
INSERT INTO email_templates (name, subject, body) VALUES
('register_confirmation', 'Welcome to Our Service', '<h1>Welcome!</h1><p>Thank you for registering with us, {{user.first_name}} {{user.last_name}}!</p><p>Please verify your email by clicking <a href="{{verification_link}}">here</a>.</p>')
ON CONFLICT (name) DO NOTHING;

INSERT INTO email_templates (name, subject, body) VALUES
('password_reset', 'Password Reset Request', '<h1>Password Reset</h1><p>Hello {{user.first_name}} {{user.last_name}},</p><p>You requested a password reset. Click <a href="{{reset_link}}">here</a> to reset your password.</p><p>If you didn''t request this, please ignore this email.</p>')
ON CONFLICT (name) DO NOTHING;

INSERT INTO email_templates (name, subject, body) VALUES
('account_deletion', 'Account Deletion Confirmation', '<h1>Account Deletion Request</h1><p>Hello {{user.first_name}} {{user.last_name}},</p><p>You requested to delete your account. This request will be processed within 30 days.</p><p>If you didn''t request this, please contact support immediately.</p>')
ON CONFLICT (name) DO NOTHING;

INSERT INTO email_templates (name, subject, body) VALUES
('otp_verification', 'Your Verification Code', '<h1>OTP Verification</h1><p>Your verification code is: <strong>{{otp_code}}</strong></p><p>Enter this code to verify your identity.</p>')
ON CONFLICT (name) DO NOTHING;

-- Create a function to update the updated_at column
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE 'plpgsql';

-- Drop triggers if they exist and create new ones for updated_at
DROP TRIGGER IF EXISTS update_smtp_settings_updated_at ON smtp_settings;
CREATE TRIGGER update_smtp_settings_updated_at BEFORE UPDATE ON smtp_settings
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

DROP TRIGGER IF EXISTS update_email_templates_updated_at ON email_templates;
CREATE TRIGGER update_email_templates_updated_at BEFORE UPDATE ON email_templates
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

DROP TRIGGER IF EXISTS update_sms_settings_updated_at ON sms_settings;
CREATE TRIGGER update_sms_settings_updated_at BEFORE UPDATE ON sms_settings
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();