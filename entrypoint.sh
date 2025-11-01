#!/bin/sh

# Wait for the database to be ready
# (This is a simple version, a more robust solution would use pg_isready)
sleep 10

# Run database migrations
flask db upgrade

# Create default admin user (if variables are set)
flask create-admin

# Start the application
exec gunicorn --bind 0.0.0.0:8080 manage:app
