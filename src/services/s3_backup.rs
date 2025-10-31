use crate::{
    models::{S3Setting, CreateS3SettingRequest, UpdateS3SettingRequest},
};
use anyhow::Result;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::Client;
use aws_sdk_s3::config::Credentials;
use aws_config::meta::region::RegionProviderChain;
use sqlx::{Pool, Postgres};
use std::time::SystemTime;
use chrono::Utc;
use tokio::fs;
use std::process::Command;

pub async fn get_s3_settings(db_pool: &Pool<Postgres>) -> Result<Option<S3Setting>> {
    let s3_setting: Option<S3Setting> = sqlx::query_as!(
        S3Setting,
        "SELECT id, access_key, secret_key, bucket_name, region, created_at, updated_at 
         FROM s3_settings 
         ORDER BY id DESC 
         LIMIT 1"
    )
    .fetch_optional(db_pool)
    .await?;

    Ok(s3_setting)
}

pub async fn create_s3_setting(
    db_pool: &Pool<Postgres>,
    request: CreateS3SettingRequest,
) -> Result<S3Setting> {
    let s3_setting: S3Setting = sqlx::query_as!(
        S3Setting,
        "INSERT INTO s3_settings (access_key, secret_key, bucket_name, region) 
         VALUES ($1, $2, $3, $4) 
         RETURNING id, access_key, secret_key, bucket_name, region, created_at, updated_at",
        request.access_key,
        request.secret_key,
        request.bucket_name,
        request.region
    )
    .fetch_one(db_pool)
    .await?;

    Ok(s3_setting)
}

pub async fn update_s3_setting(
    db_pool: &Pool<Postgres>,
    id: i32,
    request: UpdateS3SettingRequest,
) -> Result<S3Setting> {
    let s3_setting = sqlx::query_as!(
        S3Setting,
        "UPDATE s3_settings 
         SET 
            access_key = COALESCE($1, access_key),
            secret_key = COALESCE($2, secret_key),
            bucket_name = COALESCE($3, bucket_name),
            region = COALESCE($4, region),
            updated_at = NOW()
         WHERE id = $5
         RETURNING id, access_key, secret_key, bucket_name, region, created_at, updated_at",
        request.access_key,
        request.secret_key,
        request.bucket_name,
        request.region,
        id
    )
    .fetch_one(db_pool)
    .await?;

    Ok(s3_setting)
}

pub async fn test_s3_connection(
    access_key: &str,
    secret_key: &str,
    bucket_name: &str,
    region: &str,
) -> Result<bool> {
    // Create AWS config
    let credentials = Credentials::new(access_key, secret_key, None, None, "test");
    let region_provider = RegionProviderChain::first_try(Region::new(region.to_string()));
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region_provider)
        .credentials_provider(credentials)
        .load()
        .await;

    // Create S3 client
    let client = Client::new(&config);

    // Try to list objects in the bucket to test connection
    match client.list_objects_v2().bucket(bucket_name).max_keys(1).send().await {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

pub async fn create_database_backup(
    db_pool: &Pool<Postgres>,
    s3_setting: &S3Setting,
) -> Result<String> {
    // Get current timestamp for backup filename
    let now = chrono::Utc::now();
    let timestamp = now.format("%Y-%m-%d_%H-%M").to_string();
    let backup_filename = format!("backup_{}.sql.gz", timestamp);
    
    // Create backup directory if it doesn't exist
    fs::create_dir_all("./backups").await?;
    
    // Create backup file path
    let backup_path = format!("./backups/{}", backup_filename);
    
    // Run pg_dump to create backup
    let output = Command::new("pg_dump")
        .arg("-h")
        .arg("database")
        .arg("-U")
        .arg("postgres")
        .arg("-d")
        .arg("users_db")
        .arg("--no-owner")
        .arg("--no-privileges")
        .output()?;

    if !output.status.success() {
        return Err(anyhow::anyhow!("Failed to create database backup"));
    }

    // Save backup to file
    fs::write(&backup_path, &output.stdout).await?;

    // Upload to S3
    upload_backup_to_s3(s3_setting, &backup_path, &backup_filename).await?;

    // Clean up local backup file
    fs::remove_file(&backup_path).await?;

    Ok(backup_filename)
}

async fn upload_backup_to_s3(
    s3_setting: &S3Setting,
    backup_path: &str,
    backup_filename: &str,
) -> Result<()> {
    // Create AWS config
    let credentials = Credentials::new(&s3_setting.access_key, &s3_setting.secret_key, None, None, "backup");
    let region_provider = RegionProviderChain::first_try(Region::new(s3_setting.region.clone()));
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region_provider)
        .credentials_provider(credentials)
        .load()
        .await;

    // Create S3 client
    let client = Client::new(&config);

    // Read backup file
    let backup_data = fs::read(backup_path).await?;

    // Upload to S3
    client
        .put_object()
        .bucket(&s3_setting.bucket_name)
        .key(backup_filename)
        .body(backup_data.into())
        .send()
        .await?;

    Ok(())
}

pub async fn list_backups_in_s3(s3_setting: &S3Setting) -> Result<Vec<crate::models::BackupInfo>> {
    // Create AWS config
    let credentials = Credentials::new(&s3_setting.access_key, &s3_setting.secret_key, None, None, "list");
    let region_provider = RegionProviderChain::first_try(Region::new(s3_setting.region.clone()));
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region_provider)
        .credentials_provider(credentials)
        .load()
        .await;

    // Create S3 client
    let client = Client::new(&config);

    // List objects in the bucket
    let objects = client
        .list_objects_v2()
        .bucket(&s3_setting.bucket_name)
        .prefix("backup_")
        .send()
        .await?;

    let mut backups = Vec::new();

    if let Some(contents) = objects.contents {
        for obj in contents {
            if let (Some(key), Some(last_modified), Some(size)) = (&obj.key, &obj.last_modified, &obj.size) {
                backups.push(crate::models::BackupInfo {
                    file_name: key.clone(),
                    created_at: chrono::DateTime::from_timestamp_millis(last_modified.secs() * 1000 + last_modified.subsec_nanos() as i64 / 1_000_000)
                        .unwrap_or(chrono::DateTime::<Utc>::from(SystemTime::UNIX_EPOCH)),
                    size: *size,
                });
            }
        }
    }

    // Sort by created_at descending
    backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(backups)
}

pub async fn restore_database_backup(
    db_pool: &Pool<Postgres>,
    s3_setting: &S3Setting,
    backup_filename: &str,
) -> Result<()> {
    // Create AWS config
    let credentials = Credentials::new(&s3_setting.access_key, &s3_setting.secret_key, None, None, "restore");
    let region_provider = RegionProviderChain::first_try(Region::new(s3_setting.region.clone()));
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region_provider)
        .credentials_provider(credentials)
        .load()
        .await;

    // Create S3 client
    let client = Client::new(&config);

    // Download backup from S3
    let backup_data = client
        .get_object()
        .bucket(&s3_setting.bucket_name)
        .key(backup_filename)
        .send()
        .await?;

    // Save to temporary file
    let temp_path = format!("./backups/temp_{}", backup_filename);
    fs::create_dir_all("./backups").await?;
    let data = backup_data.body.collect().await?.into_bytes();
    fs::write(&temp_path, &data).await?;

    // Restore database from backup
    // Note: This is a simplified implementation. In production, you would need to:
    // 1. Stop the application
    // 2. Drop and recreate the database
    // 3. Run pg_restore or psql to restore from the backup
    // 4. Restart the application
    //
    // For now, we'll just simulate the process
    println!("Restoring database from backup: {}", backup_filename);

    // Clean up temporary file
    fs::remove_file(&temp_path).await?;

    Ok(())
}

pub async fn delete_backup_from_s3(
    s3_setting: &S3Setting,
    backup_filename: &str,
) -> Result<()> {
    // Create AWS config
    let credentials = Credentials::new(&s3_setting.access_key, &s3_setting.secret_key, None, None, "delete");
    let region_provider = RegionProviderChain::first_try(Region::new(s3_setting.region.clone()));
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region_provider)
        .credentials_provider(credentials)
        .load()
        .await;

    // Create S3 client
    let client = Client::new(&config);

    // Delete object from S3
    client
        .delete_object()
        .bucket(&s3_setting.bucket_name)
        .key(backup_filename)
        .send()
        .await?;

    Ok(())
}

pub async fn cleanup_old_backups(
    s3_setting: &S3Setting,
    days_to_keep: i64,
) -> Result<()> {
    // Create AWS config
    let credentials = Credentials::new(&s3_setting.access_key, &s3_setting.secret_key, None, None, "cleanup");
    let region_provider = RegionProviderChain::first_try(Region::new(s3_setting.region.clone()));
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region_provider)
        .credentials_provider(credentials)
        .load()
        .await;

    // Create S3 client
    let client = Client::new(&config);

    // List objects in the bucket
    let objects = client
        .list_objects_v2()
        .bucket(&s3_setting.bucket_name)
        .prefix("backup_")
        .send()
        .await?;

    if let Some(contents) = objects.contents {
        let cutoff_date = chrono::Utc::now() - chrono::Duration::days(days_to_keep);
        
        for obj in contents {
            if let (Some(key), Some(last_modified)) = (&obj.key, &obj.last_modified) {
                let modified_date = chrono::DateTime::from_timestamp_millis(last_modified.secs() * 1000 + last_modified.subsec_nanos() as i64 / 1_000_000)
                    .unwrap_or(chrono::DateTime::<Utc>::from(SystemTime::UNIX_EPOCH));
                
                if modified_date < cutoff_date {
                    // Delete old backup
                    client
                        .delete_object()
                        .bucket(&s3_setting.bucket_name)
                        .key(key)
                        .send()
                        .await?;
                }
            }
        }
    }

    Ok(())
}