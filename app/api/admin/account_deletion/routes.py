from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required
from app.models import db, User
from app.api.decorators import admin_required
from datetime import datetime

admin_account_deletion_bp = Blueprint('admin_account_deletion_bp', __name__)

@admin_account_deletion_bp.route('/pending', methods=['GET'])
@jwt_required()
@admin_required()
def get_pending_deletion_requests():
    pending_users = User.query.filter(User.deletion_requested_at.isnot(None), User.deletion_approved_at.is_(None), User.deletion_rejected_at.is_(None)).all()
    user_list = [{
        "id": str(user.id),
        "email": user.email,
        "requested_at": user.deletion_requested_at.isoformat()
    } for user in pending_users]
    return jsonify(success=True, data=user_list), 200

@admin_account_deletion_bp.route('/<user_id>/approve', methods=['POST'])
@jwt_required()
@admin_required()
def approve_account_deletion(user_id):
    user = User.query.get(user_id)
    if not user or not user.deletion_requested_at:
        return jsonify(success=False, message="User not found or no deletion request."), 404

    user.deletion_approved_at = datetime.utcnow()
    # Here you would typically perform the actual deletion or anonymization
    user.is_active = False # Soft delete
    db.session.commit()

    # In a real app, send a confirmation email to the user
    return jsonify(success=True, message="Account deletion approved."), 200

@admin_account_deletion_bp.route('/<user_id>/reject', methods=['POST'])
@jwt_required()
@admin_required()
def reject_account_deletion(user_id):
    user = User.query.get(user_id)
    if not user or not user.deletion_requested_at:
        return jsonify(success=False, message="User not found or no deletion request."), 404

    reason = request.json.get('reason', 'No reason provided.')
    user.deletion_rejected_at = datetime.utcnow()
    user.deletion_rejection_reason = reason
    user.deletion_requested_at = None # Clear the request
    db.session.commit()

    # In a real app, send a notification email to the user
    return jsonify(success=True, message="Account deletion rejected."), 200
