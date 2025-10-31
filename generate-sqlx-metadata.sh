#!/bin/bash

# Generate SQLx query metadata
echo "Generating SQLx query metadata..."

# Create a temporary database container
docker run -d --name temp-db \
  -e POSTGRES_DB=users_db \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -p 5433:5432 \
  postgres:16-alpine

# Wait for the database to be ready
echo "Waiting for database to start..."
sleep 10

# Generate the metadata
echo "Running sqlx prepare..."
DATABASE_URL="postgresql://postgres:postgres@localhost:5433/users_db" cargo sqlx prepare --database-url "postgresql://postgres:postgres@localhost:5433/users_db"

# Stop and remove the temporary database container
docker stop temp-db
docker rm temp-db

echo "SQLx query metadata generated successfully!"