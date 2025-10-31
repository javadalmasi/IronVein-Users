# User Management API

This is a comprehensive user management API built with Rust and Axum. It provides functionality for user registration, authentication, profile management, playlist management, watch history, subscriptions, session management, account deletion, and administrative features including email/SMS configuration and database backups.

## Features

- **User Registration & Authentication**: Secure user registration and JWT-based authentication system
- **Profile Management**: Update user profiles and manage personal information
- **Content Management**: Create and manage playlists, watch history, and subscriptions
- **Session Management**: Track and manage user sessions across devices
- **Account Deletion**: Request, approve, and process account deletions
- **Admin Panel**: Comprehensive admin functionality for user management
- **Email/SMS Services**: Configure SMTP and SMS settings with template support
- **Database Backups**: Automated S3-based database backup system
- **Security**: Password hashing, email verification, and role-based access control

## Routes and Functionality

### Health Check

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/health` | Health check endpoint to verify the application is running |

### Authentication Routes

| Method | Route | Description |
|--------|-------|-------------|
| `POST` | `/api/auth/register` | Register a new user account. Requires first name, last_name, email/phone, and password. Validates that either email or phone is provided. Checks for existing users with same email/phone. Hashes password using Argon2. Generates email verification token. Creates default playlists ("Watch Later" and "Default Playlist"). Returns JWT token and user profile. |
| `POST` | `/api/auth/login` | Authenticate user with email/phone and password. Finds user by email or phone. Verifies password using Argon2. Generates JWT token. Returns token and user profile. |
| `POST` | `/api/auth/request-password-reset` | Request password reset email by providing email. Finds user by email. Generates password reset token that expires in 15 minutes. Updates user with reset token and expiry. Sends password reset email using configured SMTP settings. |
| `POST` | `/api/auth/reset-password` | Reset user password with token. Finds user by reset token that hasn't expired. Hashes new password using Argon2. Updates user's password and clears reset token fields. |
| `POST` | `/api/auth/verify-password-reset-token` | Verify if password reset token is valid. Checks if token exists and hasn't expired. Returns boolean result. |

### User Profile Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/user/profile` | Get current user's profile. Extracts user ID from JWT token. Retrieves user profile from database. Returns user profile data. |
| `POST` | `/api/user/profile` | Update current user's profile. Extracts user ID from JWT token. Accepts optional first_name, last_name, and email. Checks if new email is already taken by another user. Updates user profile in database. Returns updated user profile. |

### Playlist Management Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/user/playlists` | Get current user's playlists. Extracts user ID from JWT token. Retrieves all playlists for user ordered by creation date. Returns list of playlists. |
| `POST` | `/api/user/playlists` | Create a new playlist for current user. Extracts user ID from JWT token. Accepts name, description, and is_public flag. Inserts new playlist into database. Returns created playlist. |
| `GET` | `/api/user/playlists/:id` | Get a specific playlist by ID. Extracts user ID from JWT token. Verifies playlist belongs to user. Retrieves playlist from database. Returns playlist data. |
| `POST` | `/api/user/playlists/:id` | Update a specific playlist by ID. Extracts user ID from JWT token. Verifies playlist belongs to user. Accepts optional name, description, and is_public flag. Updates playlist in database. Returns updated playlist. |
| `POST` | `/api/user/playlists/:id/add` | Add a video to a specific playlist. Extracts user ID from JWT token. Verifies playlist belongs to user. Accepts video_id and optional position. Adds video to playlist, placing at end if no position specified. |
| `POST` | `/api/user/playlists/:id/remove` | Remove a video from a specific playlist. Extracts user ID from JWT token. Verifies playlist belongs to user. Accepts video_id. Removes video from playlist. |
| `DELETE` | `/api/user/playlists/:id` | Delete a specific playlist by ID. Extracts user ID from JWT token. Verifies playlist belongs to user. Deletes playlist from database (along with all videos due to CASCADE). |

### Watch History Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/user/history` | Get current user's watch history. Extracts user ID from JWT token. Retrieves watch history records ordered by watched_at descending. Returns list of watch history entries. |
| `POST` | `/api/user/history` | Add a video to current user's watch history. Extracts user ID from JWT token. Accepts video_id and optional progress in seconds. Inserts or updates watch history record. |

### Subscription Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/user/subscriptions` | Get current user's subscriptions. Extracts user ID from JWT token. Retrieves all channel subscriptions ordered by subscribed_at descending. Returns list of channel IDs. |
| `POST` | `/api/user/subscribe` | Subscribe to a channel. Extracts user ID from JWT token. Accepts channel_id. Inserts subscription record if not already subscribed. |
| `POST` | `/api/user/unsubscribe` | Unsubscribe from a channel. Extracts user ID from JWT token. Accepts channel_id. Deletes subscription record. |

### Session Management Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/user/sessions` | Get current user's active sessions. Extracts user ID from JWT token. Retrieves all active sessions for user ordered by creation date. Returns list of sessions with user agent and IP address information. |
| `DELETE` | `/api/user/sessions/:id` | Deactivate a specific session by ID. Extracts user ID from JWT token. Updates session to inactive. |
| `DELETE` | `/api/user/sessions` | Deactivate all other sessions except current one. Extracts user ID and current session ID from JWT token. Updates all user sessions except current to inactive. |

### Account Deletion Routes

| Method | Route | Description |
|--------|-------|-------------|
| `POST` | `/api/user/account-deletion/request` | Request account deletion. Extracts user ID from JWT token. Accepts password for verification. Marks user as deletion requested. Sends notification to admin. |
| `GET` | `/api/user/account-deletion/status` | Get account deletion status. Extracts user ID from JWT token. Returns current deletion status (requested, approved, rejected) for user. |

### Admin User Management Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/admin/users` | Get all users (with pagination/search). Requires admin role. Accepts page, limit, and search query parameters. Returns paginated list of users filtered by search term. |
| `POST` | `/api/admin/users` | Create a new user. Requires admin role. Accepts first_name, last_name, email, phone, password, and role. Validates uniqueness of email/phone. Hashes password. Creates user with auto-verified status. |
| `GET` | `/api/admin/users/:id` | Get a specific user by ID. Requires admin role. Returns user profile data. |
| `POST` | `/api/admin/users/:id` | Update a specific user by ID. Requires admin role. Accepts optional first_name, last_name, email, phone, is_active, and role. Validates email uniqueness. Updates user in database. |
| `DELETE` | `/api/admin/users/:id` | Delete a specific user by ID. Requires admin role. Prevents admin from deleting themselves. Performs soft delete by setting is_active to false. |

### Admin SMTP Settings Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/admin/smtp-settings` | Get SMTP settings. Requires admin role. Returns current SMTP configuration. |
| `POST` | `/api/admin/smtp-settings` | Create SMTP settings. Requires admin role. Accepts host, port, username, password, sender_name, and sender_email. Stores encrypted settings in database. |
| `POST` | `/api/admin/smtp-settings/:id` | Update SMTP settings by ID. Requires admin role. Accepts optional host, port, username, password, sender_name, and sender_email. Updates settings in database. |

### Admin Email Template Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/admin/email-templates` | Get all email templates. Requires admin role. Returns list of all email templates. |
| `GET` | `/api/admin/email-templates/:name` | Get a specific email template by name. Requires admin role. Returns email template with name, subject, and body. |
| `POST` | `/api/admin/email-templates` | Create an email template. Requires admin role. Accepts name, subject, and body. Stores template in database. |
| `POST` | `/api/admin/email-templates/:id` | Update an email template by ID. Requires admin role. Accepts optional name, subject, and body. Updates template in database. |

### Admin SMS Settings Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/admin/sms-settings` | Get SMS settings. Requires admin role. Returns current SMS configuration. |
| `POST` | `/api/admin/sms-settings` | Create SMS settings. Requires admin role. Accepts api_key. Stores encrypted settings in database. |
| `POST` | `/api/admin/sms-settings/:id` | Update SMS settings by ID. Requires admin role. Accepts optional api_key. Updates settings in database. |
| `GET` | `/api/admin/sms-credit` | Get SMS credit balance. Requires admin role. Connects to SMS provider API and retrieves current credit balance. |

### Admin Test Routes

| Method | Route | Description |
|--------|-------|-------------|
| `POST` | `/api/admin/test-email` | Send a test email. Requires admin role. Accepts recipient email address. Sends test email using "register_confirmation" template with admin user's details. |
| `POST` | `/api/admin/test-sms` | Send a test SMS. Requires admin role. Accepts recipient phone number. Generates 6-digit OTP code and sends via SMS provider. |

### Admin Account Deletion Routes (Pending Deletions)

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/admin/account-deletion/pending` | Get users pending deletion. Requires admin role. Returns list of users who have requested account deletion but not yet approved/rejected. |
| `POST` | `/api/admin/account-deletion/:id/approve` | Approve account deletion for a user. Requires admin role. Accepts user ID. Marks user's deletion as approved and performs actual deletion. |
| `POST` | `/api/admin/account-deletion/:id/reject` | Reject account deletion for a user. Requires admin role. Accepts user ID and rejection reason. Marks user's deletion as rejected and preserves account. |

### Admin S3 Backup Routes

| Method | Route | Description |
|--------|-------|-------------|
| `GET` | `/api/admin/s3-settings` | Get S3 settings. Requires admin role. Returns current S3 backup configuration. |
| `POST` | `/api/admin/s3-settings` | Create S3 settings. Requires admin role. Accepts access_key, secret_key, bucket_name, and region. Stores encrypted settings in database. |
| `POST` | `/api/admin/s3-settings/:id` | Update S3 settings by ID. Requires admin role. Accepts optional access_key, secret_key, bucket_name, and region. Updates settings in database. |
| `POST` | `/api/admin/s3-settings/test` | Test S3 connection. Requires admin role. Accepts access_key, secret_key, bucket_name, and region. Attempts to connect to S3 service to verify credentials. |
| `POST` | `/api/admin/backups` | Create database backup. Requires admin role. Uses configured S3 settings to create and upload database backup file with timestamped filename. |
| `GET` | `/api/admin/backups` | List available backups. Requires admin role. Lists all backup files in configured S3 bucket. |
| `POST` | `/api/admin/backups/:id/restore` | Restore from backup. Requires admin role. Accepts backup file name. Downloads and restores database from specified backup file. |
| `DELETE` | `/api/admin/backups/:id` | Delete a backup. Requires admin role. Accepts backup file name. Deletes specified backup file from S3 bucket. |
| `POST` | `/api/admin/backups/cleanup` | Cleanup old backups. Requires admin role. Removes backup files older than 7 days from S3 bucket. |

## Authentication

Most endpoints require authentication via JWT token. Include the token in the Authorization header:

```
Authorization: Bearer <your-jwt-token>
```

Admin routes require the user to have the `admin` role.

## Data Models

### User Model
- `id`: UUID - Unique identifier for the user
- `first_name`: String - User's first name
- `last_name`: String - User's last name
- `email`: String (optional) - User's email address
- `phone`: String (optional) - User's phone number
- `password_hash`: String - Argon2-hashed password
- `is_verified`: Boolean - Email verification status
- `is_active`: Boolean - Account activation status
- `role`: UserRole (user/admin) - User's role in the system
- `created_at`: DateTime - Timestamp when user was created
- `updated_at`: DateTime - Timestamp when user was last updated
- `email_verification_token`: String (optional) - Token for email verification
- `password_reset_token`: String (optional) - Token for password reset
- `password_reset_expires`: DateTime (optional) - Expiry time for password reset token
- `deletion_requested_at`: DateTime (optional) - Timestamp when deletion was requested
- `deletion_approved_at`: DateTime (optional) - Timestamp when deletion was approved
- `deletion_rejected_at`: DateTime (optional) - Timestamp when deletion was rejected
- `deletion_rejection_reason`: String (optional) - Reason for deletion rejection

### Playlist Model
- `id`: UUID - Unique identifier for the playlist
- `user_id`: UUID - Reference to the owner user
- `name`: String - Playlist name
- `description`: String (optional) - Playlist description
- `is_public`: Boolean - Visibility status of the playlist
- `created_at`: DateTime - Timestamp when playlist was created
- `updated_at`: DateTime - Timestamp when playlist was last updated

### Session Model
- `id`: UUID - Unique identifier for the session
- `user_id`: UUID - Reference to the user
- `token`: String - Session token
- `user_agent`: String (optional) - Client user agent
- `ip_address`: IpNetwork (optional) - Client IP address
- `created_at`: DateTime - Timestamp when session was created
- `expires_at`: DateTime - Timestamp when session expires
- `is_active`: Boolean - Session activity status
- `updated_at`: DateTime - Timestamp when session was last updated

### Email Template Model
- `id`: Integer - Unique identifier for the template
- `name`: String - Template name (e.g., "register_confirmation", "password_reset")
- `subject`: String - Email subject template
- `body`: String - Email body template with placeholders
- `created_at`: DateTime - Timestamp when template was created
- `updated_at`: DateTime - Timestamp when template was last updated

### S3 Setting Model
- `id`: Integer - Unique identifier for the setting
- `access_key`: String - AWS access key
- `secret_key`: String - AWS secret key
- `bucket_name`: String - S3 bucket name
- `region`: String - AWS region
- `created_at`: DateTime - Timestamp when setting was created
- `updated_at`: DateTime - Timestamp when setting was last updated

### Backup Info Model
- `file_name`: String - Backup file name
- `created_at`: DateTime - Timestamp when backup was created
- `size`: i64 - Size of backup file in bytes

## Roles

The application supports two user roles:

- **User**: Regular users with access to profile, playlists, history, and subscriptions
- **Admin**: Full access to admin panel, user management, and system configuration

## Error Handling

All API endpoints return JSON responses with the following structure:

```json
{
  "success": true/false,
  "data": {...},
  "message": "Optional message"
}
```

## Environment Variables

The application requires the following environment variables:

- `DATABASE_URL`: PostgreSQL database connection string
- `JWT_SECRET`: Secret key for JWT token signing
- `RESET_PASSWORD_URL`: URL for password reset (optional, defaults to localhost)

## Database

The application uses PostgreSQL as its primary database. SQLx is used for type-safe database queries and migrations.

## License

This project is licensed under the MIT License.