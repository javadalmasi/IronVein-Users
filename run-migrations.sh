#!/bin/bash

# Wait for database to be ready
until docker exec users-database-1 pg_isready -U postgres -d users_db; do
  echo "Waiting for database to be ready..."
  sleep 2
done

# Run migrations
echo "Running migrations..."
docker exec -i users-database-1 psql -U postgres -d users_db < /root/app/users/migrations/001_create_users_tables.sql
docker exec -i users-database-1 psql -U postgres -d users_db < /root/app/users/migrations/002_add_smtp_sms_password_reset_tables.sql
docker exec -i users-database-1 psql -U postgres -d users_db < /root/app/users/migrations/003_add_sessions_table.sql
docker exec -i users-database-1 psql -U postgres -d users_db < /root/app/users/migrations/004_add_s3_settings_table.sql
docker exec -i users-database-1 psql -U postgres -d users_db < /root/app/users/migrations/005_add_account_deletion_columns.sql

echo "Migrations completed!"