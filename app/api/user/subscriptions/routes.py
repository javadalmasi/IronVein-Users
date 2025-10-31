from flask import Blueprint, request, jsonify
from flask_jwt_extended import jwt_required, get_jwt_identity
from app.models import db, Subscription, User

subscriptions_bp = Blueprint('subscriptions_bp', __name__)

@subscriptions_bp.route('', methods=['GET'])
@jwt_required()
def get_subscriptions():
    user_id = get_jwt_identity()
    subscriptions = Subscription.query.filter_by(subscriber_id=user_id).order_by(Subscription.subscribed_at.desc()).all()
    channel_ids = [str(sub.channel_id) for sub in subscriptions]
    return jsonify(success=True, data=channel_ids), 200

@subscriptions_bp.route('/subscribe', methods=['POST'])
@jwt_required()
def subscribe():
    subscriber_id = get_jwt_identity()
    data = request.get_json()
    channel_id = data.get('channel_id')

    if not channel_id:
        return jsonify(success=False, message="channel_id is required."), 400

    if subscriber_id == channel_id:
        return jsonify(success=False, message="Cannot subscribe to yourself."), 400

    channel = User.query.get(channel_id)
    if not channel:
        return jsonify(success=False, message="Channel not found."), 404

    existing_subscription = Subscription.query.filter_by(subscriber_id=subscriber_id, channel_id=channel_id).first()
    if existing_subscription:
        return jsonify(success=False, message="Already subscribed."), 400

    new_subscription = Subscription(
        subscriber_id=subscriber_id,
        channel_id=channel_id
    )
    db.session.add(new_subscription)
    db.session.commit()

    return jsonify(success=True, message="Subscribed successfully."), 200

@subscriptions_bp.route('/unsubscribe', methods=['POST'])
@jwt_required()
def unsubscribe():
    subscriber_id = get_jwt_identity()
    data = request.get_json()
    channel_id = data.get('channel_id')

    if not channel_id:
        return jsonify(success=False, message="channel_id is required."), 400

    subscription = Subscription.query.filter_by(subscriber_id=subscriber_id, channel_id=channel_id).first()
    if not subscription:
        return jsonify(success=False, message="Not subscribed to this channel."), 400

    db.session.delete(subscription)
    db.session.commit()

    return jsonify(success=True, message="Unsubscribed successfully."), 200
