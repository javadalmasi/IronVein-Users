# User Management API (Python/Flask)

This is a comprehensive user management API built with Python and Flask, rewritten from the original Rust version. It provides functionality for user registration, authentication, profile management, playlist management, watch history, subscriptions, session management, account deletion, and administrative features including email/SMS configuration and database backups.

## Features

- **User Registration & Authentication**: Secure user registration and JWT-based authentication system.
- **Profile Management**: Update user profiles and manage personal information.
- **Content Management**: Create and manage playlists, watch history, and subscriptions.
- **Session Management**: Track and manage user sessions across devices.
- **Account Deletion**: Request, approve, and process account deletions.
- **Admin Panel**: Comprehensive admin functionality for user management and system configuration.
- **Database Backups**: Automated S3-based database backup system running every 6 hours.

## Getting Started

### Prerequisites

- Docker
- Docker Compose

### Installation

1. Clone the repository.
2. Create a `.env` file from the `.env.example` (if provided) and fill in your environment variables.
3. Build and run the application using Docker Compose:
   ```sh
   sudo docker compose up --build
   ```

The API will be available at `http://localhost:8082`.

## Postman Collection

A Postman collection is available in the root of the repository: `postman_collection.json`. You can import this file into Postman to easily test the API endpoints.

The collection uses the following variables:
- `{{base_url}}`: The base URL of the API (defaults to `http://localhost:8082`).
- `{{auth_token}}`: The JWT token for a regular user.
- `{{admin_token}}`: The JWT token for an admin user.

After logging in as a user or an admin, manually copy the token from the response and paste it into the corresponding variable in your Postman environment to authenticate subsequent requests.

## API Routes

A full list of all implemented API routes is available in the Postman collection. Key functionalities include:

### Authentication
- `POST /api/auth/register`
- `POST /api/auth/login`
- `POST /api/auth/request-password-reset`
- `POST /api/auth/reset-password`

### User Profile
- `GET /api/user/profile`
- `POST /api/user/profile`

### Content Management
- `GET, POST /api/user/playlists`
- `GET, POST, DELETE /api/user/playlists/:id`
- `GET, POST /api/user/history`
- `GET, POST /api/user/subscriptions`
- `POST /api/user/subscriptions/subscribe`
- `POST /api/user/subscriptions/unsubscribe`

### Session Management
- `GET, DELETE /api/user/sessions`
- `DELETE /api/user/sessions/:id`

### Account Deletion
- `POST /api/user/account-deletion/request`
- `GET /api/user/account-deletion/status`

### Admin Panel
- `GET, POST /api/admin/users`
- `GET, POST, DELETE /api/admin/users/:id`
- `GET, POST /api/admin/settings/smtp-settings`
- `GET, POST /api/admin/settings/sms-settings`
- `GET, POST /api/admin/settings/email-templates`
- `GET, POST /api/admin/backups/s3-settings`
- `GET, POST /api/admin/backups`
- `GET /api/admin/account-deletion/pending`
- `POST /api/admin/account-deletion/:id/approve`
- `POST /api/admin/account-deletion/:id/reject`

## Environment Variables
- `DATABASE_URL`: PostgreSQL connection string.
- `JWT_SECRET`: Secret key for JWT signing (at least 32 characters long).
- `SECRET_KEY`: Secret key for Flask application.
- `S3_ACCESS_KEY`, `S3_SECRET_KEY`, `S3_BUCKET_NAME`, `S3_REGION`: Credentials for S3 backup.
- `POSTGRES_DB`, `POSTGRES_USER`, `POSTGRES_PASSWORD`: PostgreSQL credentials.
- `ADMIN_EMAIL`, `ADMIN_PASSWORD`: Credentials for the default admin user, created on first startup.

## License

This project is licensed under the MIT License.
