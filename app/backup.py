import os
import subprocess
import boto3
from botocore.exceptions import NoCredentialsError
from datetime import datetime

def backup_database():
    """
    Creates a backup of the PostgreSQL database and uploads it to S3.
    """
    db_name = os.environ.get('POSTGRES_DB')
    db_user = os.environ.get('POSTGRES_USER')
    db_pass = os.environ.get('POSTGRES_PASSWORD')
    db_host = 'database' # Service name in docker-compose

    s3_access_key = os.environ.get('S3_ACCESS_KEY')
    s3_secret_key = os.environ.get('S3_SECRET_KEY')
    s3_bucket_name = os.environ.get('S3_BUCKET_NAME')
    s3_region = os.environ.get('S3_REGION')

    if not all([db_name, db_user, db_pass, s3_access_key, s3_secret_key, s3_bucket_name, s3_region]):
        print("Backup script is missing required environment variables.")
        return

    timestamp = datetime.now().strftime('%Y-%m-%d_%H-%M-%S')
    backup_file_name = f'backup_{timestamp}.sql.gz'
    backup_file_path = f'/tmp/{backup_file_name}'

    # Create database backup
    pg_dump_cmd = f'pg_dump -h {db_host} -U {db_user} -d {db_name} | gzip > {backup_file_path}'
    env = os.environ.copy()
    env['PGPASSWORD'] = db_pass

    try:
        subprocess.run(pg_dump_cmd, shell=True, check=True, env=env)
        print(f"Database backup created successfully: {backup_file_path}")
    except subprocess.CalledProcessError as e:
        print(f"Error creating database backup: {e}")
        return

    # Upload to S3
    s3 = boto3.client('s3', aws_access_key_id=s3_access_key,
                      aws_secret_access_key=s3_secret_key,
                      region_name=s3_region)
    try:
        s3.upload_file(backup_file_path, s3_bucket_name, backup_file_name)
        print(f"Backup uploaded to S3 successfully: {backup_file_name}")
    except NoCredentialsError:
        print("Credentials not available for S3 upload.")
    except Exception as e:
        print(f"Error uploading backup to S3: {e}")
    finally:
        # Clean up local backup file
        if os.path.exists(backup_file_path):
            os.remove(backup_file_path)
            print(f"Local backup file removed: {backup_file_path}")

if __name__ == '__main__':
    backup_database()
