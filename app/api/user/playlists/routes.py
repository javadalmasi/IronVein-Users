from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity
from app.models import db, Playlist, User

playlists_bp = Blueprint('playlists_bp', __name__)

@playlists_bp.route('', methods=['GET'])
@jwt_required()
def get_playlists():
    user_id = get_jwt_identity()
    playlists = Playlist.query.filter_by(user_id=user_id).order_by(Playlist.created_at).all()
    playlist_list = [{
        "id": str(p.id),
        "name": p.name,
        "description": p.description,
        "is_public": p.is_public
    } for p in playlists]
    return jsonify(success=True, data=playlist_list), 200

@playlists_bp.route('', methods=['POST'])
@jwt_required()
def create_playlist():
    user_id = get_jwt_identity()
    data = request.get_json()
    name = data.get('name')
    description = data.get('description')
    is_public = data.get('is_public', False)

    if not name:
        return jsonify(success=False, message="Playlist name is required."), 400

    new_playlist = Playlist(
        user_id=user_id,
        name=name,
        description=description,
        is_public=is_public
    )
    db.session.add(new_playlist)
    db.session.commit()

    return jsonify(success=True, message="Playlist created.", data={"id": str(new_playlist.id)}), 201

@playlists_bp.route('/<uuid:playlist_id>', methods=['GET'])
@jwt_required()
def get_playlist(playlist_id):
    user_id = get_jwt_identity()
    playlist = Playlist.query.filter_by(id=str(playlist_id), user_id=user_id).first()
    if not playlist:
        return jsonify(success=False, message="Playlist not found."), 404

    return jsonify(success=True, data={
        "id": str(playlist.id),
        "name": playlist.name,
        "description": playlist.description,
        "is_public": playlist.is_public
    }), 200

@playlists_bp.route('/<uuid:playlist_id>', methods=['POST'])
@jwt_required()
def update_playlist(playlist_id):
    user_id = get_jwt_identity()
    playlist = Playlist.query.filter_by(id=str(playlist_id), user_id=user_id).first()
    if not playlist:
        return jsonify(success=False, message="Playlist not found."), 404

    data = request.get_json()
    playlist.name = data.get('name', playlist.name)
    playlist.description = data.get('description', playlist.description)
    playlist.is_public = data.get('is_public', playlist.is_public)

    db.session.commit()
    return jsonify(success=True, message="Playlist updated."), 200

@playlists_bp.route('/<uuid:playlist_id>', methods=['DELETE'])
@jwt_required()
def delete_playlist(playlist_id):
    user_id = get_jwt_identity()
    playlist = Playlist.query.filter_by(id=str(playlist_id), user_id=user_id).first()
    if not playlist:
        return jsonify(success=False, message="Playlist not found."), 404

    db.session.delete(playlist)
    db.session.commit()
    return jsonify(success=True, message="Playlist deleted."), 200
