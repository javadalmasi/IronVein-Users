from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required
from app.models import db, SmtpSetting, SmsSetting, EmailTemplate
from app.api.decorators import admin_required
# For sending test emails/SMS, you would import your mail/sms sending library here
# For example: import smtplib

settings_bp = Blueprint('settings_bp', __name__)

# SMTP Settings
@settings_bp.route('/smtp-settings', methods=['GET'])
@jwt_required()
@admin_required()
def get_smtp_settings():
    settings = SmtpSetting.query.first()
    if settings:
        return jsonify(success=True, data={
            "id": settings.id,
            "host": settings.host,
            "port": settings.port,
            "username": settings.username,
            "sender_name": settings.sender_name,
            "sender_email": settings.sender_email
        })
    return jsonify(success=True, data=None)

@settings_bp.route('/smtp-settings', methods=['POST'])
@jwt_required()
@admin_required()
def create_smtp_settings():
    if SmtpSetting.query.first():
        return jsonify(success=False, message="SMTP settings already exist."), 400
    data = request.get_json()
    new_settings = SmtpSetting(**data)
    db.session.add(new_settings)
    db.session.commit()
    return jsonify(success=True, message="SMTP settings created."), 201

# SMS Settings
@settings_bp.route('/sms-settings', methods=['GET'])
@jwt_required()
@admin_required()
def get_sms_settings():
    settings = SmsSetting.query.first()
    if settings:
        return jsonify(success=True, data={"id": settings.id}) # Do not expose API key
    return jsonify(success=True, data=None)

@settings_bp.route('/sms-settings', methods=['POST'])
@jwt_required()
@admin_required()
def create_sms_settings():
    if SmsSetting.query.first():
        return jsonify(success=False, message="SMS settings already exist."), 400
    data = request.get_json()
    new_settings = SmsSetting(**data)
    db.session.add(new_settings)
    db.session.commit()
    return jsonify(success=True, message="SMS settings created."), 201

# Email Templates
@settings_bp.route('/email-templates', methods=['GET'])
@jwt_required()
@admin_required()
def get_email_templates():
    templates = EmailTemplate.query.all()
    return jsonify(success=True, data=[{"id": t.id, "name": t.name, "subject": t.subject} for t in templates])

@settings_bp.route('/email-templates', methods=['POST'])
@jwt_required()
@admin_required()
def create_email_template():
    data = request.get_json()
    new_template = EmailTemplate(**data)
    db.session.add(new_template)
    db.session.commit()
    return jsonify(success=True, message="Email template created."), 201

@settings_bp.route('/email-templates/<int:template_id>', methods=['GET'])
@jwt_required()
@admin_required()
def get_email_template(template_id):
    template = EmailTemplate.query.get(template_id)
    if not template:
        return jsonify(success=False, message="Template not found."), 404
    return jsonify(success=True, data={"id": t.id, "name": t.name, "subject": t.subject, "body": t.body})

# Test Routes
@settings_bp.route('/test-email', methods=['POST'])
@jwt_required()
@admin_required()
def test_email():
    # Logic to send a test email using configured SMTP settings
    return jsonify(success=True, message="Test email sent (simulation).")

@settings_bp.route('/test-sms', methods=['POST'])
@jwt_required()
@admin_required()
def test_sms():
    # Logic to send a test SMS using configured SMS settings
    return jsonify(success=True, message="Test SMS sent (simulation).")
