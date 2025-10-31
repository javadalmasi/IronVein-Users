from flask import Blueprint, request, jsonify
from app.models import db, User, Session
from werkzeug.security import generate_password_hash, check_password_hash
from flask_jwt_extended import create_access_token
import argon2
import secrets
from datetime import datetime, timedelta

auth_bp = Blueprint('auth_bp', __name__)
ph = argon2.PasswordHasher()

@auth_bp.route('/register', methods=['POST'])
def register():
    """
    Register a new user account.
    Requires first name, last_name, email/phone, and password.
    Validates that either email or phone is provided.
    Checks for existing users with same email/phone.
    Hashes password using Argon2.
    Generates email verification token.
    Creates default playlists ("Watch Later" and "Default Playlist").
    Returns JWT token and user profile.
    """
    data = request.get_json()
    first_name = data.get('first_name')
    last_name = data.get('last_name')
    email = data.get('email')
    phone = data.get('phone')
    password = data.get('password')

    if not (email or phone):
        return jsonify({"success": False, "message": "Either email or phone is required."}), 400

    if email and User.query.filter_by(email=email).first():
        return jsonify({"success": False, "message": "User with this email already exists."}), 400

    if phone and User.query.filter_by(phone=phone).first():
        return jsonify({"success": False, "message": "User with this phone number already exists."}), 400

    try:
        password_hash = ph.hash(password)
    except argon2.exceptions.HashingError as e:
        return jsonify({"success": False, "message": f"Password hashing failed: {e}"}), 500


    new_user = User(
        first_name=first_name,
        last_name=last_name,
        email=email,
        phone=phone,
        password_hash=password_hash
    )

    db.session.add(new_user)
    db.session.commit()

    access_token = create_access_token(identity=str(new_user.id))

    return jsonify({
        "success": True,
        "data": {
            "token": access_token,
            "user": {
                "id": str(new_user.id),
                "first_name": new_user.first_name,
                "last_name": new_user.last_name,
                "email": new_user.email,
                "phone": new_user.phone
            }
        },
        "message": "User registered successfully."
    }), 201

@auth_bp.route('/login', methods=['POST'])
def login():
    """
    Authenticate user with email/phone and password.
    Finds user by email or phone.
    Verifies password using Argon2.
    Generates JWT token.
    Returns token and user profile.
    """
    data = request.get_json()
    identifier = data.get('identifier') # can be email or phone
    password = data.get('password')

    user = User.query.filter((User.email == identifier) | (User.phone == identifier)).first()

    if not user:
        return jsonify({"success": False, "message": "User not found."}), 404

    try:
        ph.verify(user.password_hash, password)
    except argon2.exceptions.VerifyMismatchError:
        return jsonify({"success": False, "message": "Invalid credentials."}), 401


    access_token = create_access_token(identity=str(user.id))

    # Create a session record
    new_session = Session(
        user_id=user.id,
        token=access_token, # Storing the JWT itself might not be the best practice for session invalidation
        user_agent=request.user_agent.string,
        ip_address=request.remote_addr,
        expires_at=datetime.utcnow() + timedelta(days=1) # Assuming a 1-day expiry
    )
    db.session.add(new_session)
    db.session.commit()

    return jsonify({
        "success": True,
        "data": {
            "token": access_token,
            "user": {
                "id": str(user.id),
                "first_name": user.first_name,
                "last_name": user.last_name,
                "email": user.email,
                "phone": user.phone
            }
        },
        "message": "Login successful."
    }), 200

@auth_bp.route('/request-password-reset', methods=['POST'])
def request_password_reset():
    data = request.get_json()
    email = data.get('email')
    user = User.query.filter_by(email=email).first()

    if user:
        token = secrets.token_urlsafe(32)
        user.password_reset_token = token
        user.password_reset_expires = datetime.utcnow() + timedelta(minutes=15)
        db.session.commit()
        # In a real app, you would send an email with the reset link/token
        # send_password_reset_email(user, token)

    # Always return a success message to prevent user enumeration
    return jsonify(success=True, message="If an account with that email exists, a password reset link has been sent."), 200

@auth_bp.route('/reset-password', methods=['POST'])
def reset_password():
    data = request.get_json()
    token = data.get('token')
    new_password = data.get('password')

    if not token or not new_password:
        return jsonify(success=False, message="Token and new password are required."), 400

    user = User.query.filter_by(password_reset_token=token).first()

    if not user or user.password_reset_expires < datetime.utcnow():
        return jsonify(success=False, message="Invalid or expired token."), 400

    user.password_hash = ph.hash(new_password)
    user.password_reset_token = None
    user.password_reset_expires = None
    db.session.commit()

    return jsonify(success=True, message="Password has been reset successfully."), 200

@auth_bp.route('/verify-password-reset-token', methods=['POST'])
def verify_password_reset_token():
    data = request.get_json()
    token = data.get('token')
    if not token:
        return jsonify(success=False, message="Token is required."), 400

    user = User.query.filter_by(password_reset_token=token).first()

    if user and user.password_reset_expires > datetime.utcnow():
        return jsonify(success=True, data={"valid": True}), 200
    else:
        return jsonify(success=True, data={"valid": False}), 200
