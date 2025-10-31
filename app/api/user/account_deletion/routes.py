from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity
from app.models import db, User
import argon2
from datetime import datetime

account_deletion_bp = Blueprint('account_deletion_bp', __name__)
ph = argon2.PasswordHasher()

@account_deletion_bp.route('/request', methods=['POST'])
@jwt_required()
def request_account_deletion():
    user_id = get_jwt_identity()
    user = User.query.get(user_id)

    password = request.json.get('password', None)
    if not password:
        return jsonify(success=False, message="Password is required for verification."), 400

    try:
        ph.verify(user.password_hash, password)
    except argon2.exceptions.VerifyMismatchError:
        return jsonify(success=False, message="Invalid password."), 401

    if user.deletion_requested_at:
        return jsonify(success=False, message="Deletion request already pending."), 400

    user.deletion_requested_at = datetime.utcnow()
    db.session.commit()

    # In a real app, you would send a notification to the admin here.

    return jsonify(success=True, message="Account deletion requested. An admin will review your request."), 200

@account_deletion_bp.route('/status', methods=['GET'])
@jwt_required()
def get_account_deletion_status():
    user_id = get_jwt_identity()
    user = User.query.get(user_id)

    status = "not_requested"
    if user.deletion_requested_at and not user.deletion_approved_at and not user.deletion_rejected_at:
        status = "pending"
    elif user.deletion_approved_at:
        status = "approved"
    elif user.deletion_rejected_at:
        status = "rejected"

    return jsonify(success=True, data={"status": status, "reason": user.deletion_rejection_reason}), 200
