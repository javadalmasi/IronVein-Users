from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity
from app.models import db, User

user_bp = Blueprint('user_bp', __name__)

@user_bp.route('/profile', methods=['GET'])
@jwt_required()
def get_user_profile():
    """
    Get current user's profile.
    Extracts user ID from JWT token.
    Retrieves user profile from database.
    Returns user profile data.
    """
    user_id = get_jwt_identity()
    user = User.query.get(user_id)

    if not user:
        return jsonify({"success": False, "message": "User not found."}), 404

    return jsonify({
        "success": True,
        "data": {
            "id": str(user.id),
            "first_name": user.first_name,
            "last_name": user.last_name,
            "email": user.email,
            "phone": user.phone
        }
    }), 200

@user_bp.route('/profile', methods=['POST'])
@jwt_required()
def update_user_profile():
    """
    Update current user's profile.
    Extracts user ID from JWT token.
    Accepts optional first_name, last_name, and email.
    Checks if new email is already taken by another user.
    Updates user profile in database.
    Returns updated user profile.
    """
    user_id = get_jwt_identity()
    user = User.query.get(user_id)

    if not user:
        return jsonify({"success": False, "message": "User not found."}), 404

    data = request.get_json()
    first_name = data.get('first_name')
    last_name = data.get('last_name')
    email = data.get('email')

    if email and email != user.email and User.query.filter_by(email=email).first():
        return jsonify({"success": False, "message": "Email is already taken."}), 400

    if first_name:
        user.first_name = first_name
    if last_name:
        user.last_name = last_name
    if email:
        user.email = email

    db.session.commit()

    return jsonify({
        "success": True,
        "data": {
            "id": str(user.id),
            "first_name": user.first_name,
            "last_name": user.last_name,
            "email": user.email,
            "phone": user.phone
        },
        "message": "Profile updated successfully."
    }), 200
