from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity
from app.models import db, WatchHistory, User
from datetime import datetime

history_bp = Blueprint('history_bp', __name__)

@history_bp.route('', methods=['GET'])
@jwt_required()
def get_history():
    user_id = get_jwt_identity()
    history_items = WatchHistory.query.filter_by(user_id=user_id).order_by(WatchHistory.watched_at.desc()).all()
    history_list = [{
        "video_id": item.video_id,
        "watched_at": item.watched_at.isoformat(),
        "progress": item.progress
    } for item in history_items]
    return jsonify(success=True, data=history_list), 200

@history_bp.route('', methods=['POST'])
@jwt_required()
def add_to_history():
    user_id = get_jwt_identity()
    data = request.get_json()
    video_id = data.get('video_id')
    progress = data.get('progress', 0)

    if not video_id:
        return jsonify(success=False, message="video_id is required."), 400

    history_item = WatchHistory.query.filter_by(user_id=user_id, video_id=video_id).first()

    if history_item:
        # Update existing record
        history_item.watched_at = datetime.utcnow()
        history_item.progress = progress
    else:
        # Create new record
        history_item = WatchHistory(
            user_id=user_id,
            video_id=video_id,
            progress=progress
        )
        db.session.add(history_item)

    db.session.commit()
    return jsonify(success=True, message="History updated."), 200
