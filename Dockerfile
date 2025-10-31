# Use an official Python runtime as a parent image
FROM python:3.9-slim

# Set the working directory in the container
WORKDIR /usr/src/app

# Copy the requirements file into the container at /usr/src/app
COPY requirements.txt ./

# Install system dependencies
RUN apt-get update && apt-get install -y postgresql-client gzip

# Install any needed packages specified in requirements.txt
RUN pip install --no-cache-dir -r requirements.txt

# Copy the rest of the application's code into the container
COPY . .

# Make port 8080 available to the world outside this container
EXPOSE 8080

# Define environment variable
ENV FLASK_APP manage.py

# Copy the entrypoint script
COPY entrypoint.sh ./

# Run the entrypoint script
ENTRYPOINT ["./entrypoint.sh"]
