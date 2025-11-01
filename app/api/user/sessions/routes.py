from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity, get_jwt
from app.models import db, Session

sessions_bp = Blueprint('sessions_bp', __name__)

@sessions_bp.route('', methods=['GET'])
@jwt_required()
def get_user_sessions():
    user_id = get_jwt_identity()
    sessions = Session.query.filter_by(user_id=user_id, is_active=True).order_by(Session.created_at).all()
    session_list = [{
        "id": str(s.id),
        "user_agent": s.user_agent,
        "ip_address": s.ip_address,
        "created_at": s.created_at.isoformat(),
        "expires_at": s.expires_at.isoformat()
    } for s in sessions]
    return jsonify(success=True, data=session_list), 200

@sessions_bp.route('/<uuid:session_id>', methods=['DELETE'])
@jwt_required()
def deactivate_session(session_id):
    user_id = get_jwt_identity()
    session = Session.query.filter_by(id=str(session_id), user_id=user_id).first()

    if not session:
        return jsonify(success=False, message="Session not found."), 404

    session.is_active = False
    db.session.commit()
    return jsonify(success=True, message="Session deactivated."), 200

@sessions_bp.route('', methods=['DELETE'])
@jwt_required()
def deactivate_all_other_sessions():
    user_id = get_jwt_identity()
    auth_header = request.headers.get('Authorization')
    current_token = auth_header.split(" ")[1] if auth_header else None

    if not current_token:
        return jsonify(success=False, message="Authorization header missing."), 401

    # Deactivate all sessions for the user except the one matching the current token
    sessions_to_deactivate = Session.query.filter(
        Session.user_id == user_id,
        Session.is_active == True,
        Session.token != current_token
    ).all()

    deactivated_count = len(sessions_to_deactivate)
    for session in sessions_to_deactivate:
        session.is_active = False

    db.session.commit()
    return jsonify(success=True, message=f"{deactivated_count} other sessions have been deactivated."), 200
