from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity
from app.models import db, User
from app.api.decorators import admin_required
import argon2

admin_bp = Blueprint('admin_bp', __name__)
ph = argon2.PasswordHasher()

@admin_bp.route('/users', methods=['GET'])
@jwt_required()
@admin_required()
def get_all_users():
    """
    Get all users (with pagination/search).
    Requires admin role.
    Accepts page, limit, and search query parameters.
    Returns paginated list of users filtered by search term.
    """
    page = request.args.get('page', 1, type=int)
    limit = request.args.get('limit', 10, type=int)
    search = request.args.get('search', '', type=str)

    query = User.query
    if search:
        search_term = f"%{search}%"
        query = query.filter(
            db.or_(
                User.first_name.ilike(search_term),
                User.last_name.ilike(search_term),
                User.email.ilike(search_term)
            )
        )

    paginated_users = query.paginate(page=page, per_page=limit, error_out=False)
    users = paginated_users.items

    user_list = []
    for user in users:
        user_list.append({
            "id": str(user.id),
            "first_name": user.first_name,
            "last_name": user.last_name,
            "email": user.email,
            "phone": user.phone,
            "is_active": user.is_active,
            "role": user.role
        })
    return jsonify({
        "success": True,
        "data": user_list,
        "pagination": {
            "total": paginated_users.total,
            "pages": paginated_users.pages,
            "page": paginated_users.page,
            "limit": paginated_users.per_page
        }
    }), 200

@admin_bp.route('/users', methods=['POST'])
@jwt_required()
@admin_required()
def create_user():
    """
    Create a new user.
    Requires admin role.
    Accepts first_name, last_name, email, phone, password, and role.
    Validates uniqueness of email/phone.
    Hashes password.
    Creates user with auto-verified status.
    """
    data = request.get_json()
    first_name = data.get('first_name')
    last_name = data.get('last_name')
    email = data.get('email')
    phone = data.get('phone')
    password = data.get('password')
    role = data.get('role', 'user')

    if not all([first_name, last_name, password, (email or phone)]):
        return jsonify(success=False, message="Missing required fields."), 400

    if email and User.query.filter_by(email=email).first():
        return jsonify(success=False, message="Email already exists."), 400

    if phone and User.query.filter_by(phone=phone).first():
        return jsonify(success=False, message="Phone number already exists."), 400

    password_hash = ph.hash(password)

    new_user = User(
        first_name=first_name,
        last_name=last_name,
        email=email,
        phone=phone,
        password_hash=password_hash,
        role=role,
        is_verified=True # Admin-created users are auto-verified
    )
    db.session.add(new_user)
    db.session.commit()

    return jsonify({
        "success": True,
        "message": "User created successfully.",
        "data": {"id": str(new_user.id)}
    }), 201

@admin_bp.route('/users/<user_id>', methods=['GET'])
@jwt_required()
@admin_required()
def get_single_user(user_id):
    user = User.query.get(str(user_id))
    if not user:
        return jsonify(success=False, message="User not found."), 404
    return jsonify(success=True, data={
        "id": str(user.id),
        "first_name": user.first_name,
        "last_name": user.last_name,
        "email": user.email,
        "phone": user.phone,
        "is_active": user.is_active,
        "role": user.role
    }), 200

@admin_bp.route('/users/<user_id>', methods=['POST'])
@jwt_required()
@admin_required()
def update_user(user_id):
    user = User.query.get(str(user_id))
    if not user:
        return jsonify(success=False, message="User not found."), 404

    data = request.get_json()
    user.first_name = data.get('first_name', user.first_name)
    user.last_name = data.get('last_name', user.last_name)
    user.email = data.get('email', user.email)
    user.phone = data.get('phone', user.phone)
    user.is_active = data.get('is_active', user.is_active)
    user.role = data.get('role', user.role)

    db.session.commit()
    return jsonify(success=True, message="User updated successfully."), 200

@admin_bp.route('/users/<user_id>', methods=['DELETE'])
@jwt_required()
@admin_required()
def delete_user(user_id):
    current_user_id = get_jwt_identity()
    if str(user_id) == current_user_id:
        return jsonify(success=False, message="Admin cannot delete themselves."), 403

    user = User.query.get(str(user_id))
    if not user:
        return jsonify(success=False, message="User not found."), 404

    # Soft delete
    user.is_active = False
    db.session.commit()

    return jsonify(success=True, message="User deactivated successfully."), 200

# Temporary route for testing purposes to make a user an admin
@admin_bp.route('/users/<user_id>/make-admin', methods=['POST'])
@jwt_required()
@admin_required() # Requires an admin to make another user an admin
def make_admin(user_id):
    user = User.query.get(str(user_id))
    if not user:
        return jsonify(success=False, message="User not found."), 404
    user.role = 'admin'
    db.session.commit()
    return jsonify(success=True, message=f"User {user.first_name} is now an admin.")
