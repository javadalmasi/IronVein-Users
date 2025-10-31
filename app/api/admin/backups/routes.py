from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required
from app.models import db, S3Setting
from app.api.decorators import admin_required
from app.backup import backup_database
import boto3
from botocore.exceptions import NoCredentialsError, ClientError
import os
import subprocess

backups_bp = Blueprint('backups_bp', __name__)

# S3 Settings Routes
@backups_bp.route('/s3-settings', methods=['GET'])
@jwt_required()
@admin_required()
def get_s3_settings():
    settings = S3Setting.query.first()
    if settings:
        return jsonify(success=True, data={
            "id": settings.id,
            "bucket_name": settings.bucket_name,
            "region": settings.region
            # Note: Do not expose secret keys
        }), 200
    return jsonify(success=True, data=None), 200

@backups_bp.route('/s3-settings', methods=['POST'])
@jwt_required()
@admin_required()
def create_s3_settings():
    if S3Setting.query.first():
        return jsonify(success=False, message="S3 settings already exist. Use update endpoint."), 400

    data = request.get_json()
    new_settings = S3Setting(
        access_key=data.get('access_key'),
        secret_key=data.get('secret_key'),
        bucket_name=data.get('bucket_name'),
        region=data.get('region')
    )
    db.session.add(new_settings)
    db.session.commit()
    return jsonify(success=True, message="S3 settings created."), 201

# Backup Management Routes
@backups_bp.route('/backups', methods=['POST'])
@jwt_required()
@admin_required()
def create_manual_backup():
    # This will trigger the backup script.
    # For a more robust solution, this should be a background job.
    try:
        backup_database()
        return jsonify(success=True, message="Backup process initiated."), 202
    except Exception as e:
        return jsonify(success=False, message=f"Backup failed: {str(e)}"), 500

@backups_bp.route('/backups', methods=['GET'])
@jwt_required()
@admin_required()
def list_backups():
    s3_settings = S3Setting.query.first()
    if not s3_settings:
        return jsonify(success=False, message="S3 settings not configured."), 400

    s3 = boto3.client('s3', aws_access_key_id=s3_settings.access_key,
                      aws_secret_access_key=s3_settings.secret_key,
                      region_name=s3_settings.region)
    try:
        response = s3.list_objects_v2(Bucket=s3_settings.bucket_name)
        backups = []
        if 'Contents' in response:
            for item in response['Contents']:
                backups.append({
                    "file_name": item['Key'],
                    "created_at": item['LastModified'].isoformat(),
                    "size": item['Size']
                })
        return jsonify(success=True, data=backups)
    except ClientError as e:
        return jsonify(success=False, message=str(e)), 500
