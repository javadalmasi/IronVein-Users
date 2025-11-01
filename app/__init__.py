import os
from flask import Flask
from flask_sqlalchemy import SQLAlchemy
from flask_migrate import Migrate
from flask_jwt_extended import JWTManager
from app.config import Config
from app.models import db

migrate = Migrate()
jwt = JWTManager()

from apscheduler.schedulers.background import BackgroundScheduler
from app.backup import backup_database

def start_scheduler():
    scheduler = BackgroundScheduler()
    scheduler.add_job(func=backup_database, trigger="interval", hours=6)
    scheduler.start()

def create_app(config_class=Config):
    app = Flask(__name__)
    app.config.from_object(config_class)

    db.init_app(app)
    migrate.init_app(app, db)
    jwt.init_app(app)

    from app.api.auth.routes import auth_bp
    from app.api.user.routes import user_bp
    from app.api.admin.routes import admin_bp
    from app.api.user.playlists.routes import playlists_bp
    from app.api.user.history.routes import history_bp
    from app.api.user.subscriptions.routes import subscriptions_bp
    from app.api.user.sessions.routes import sessions_bp
    from app.api.user.account_deletion.routes import account_deletion_bp
    from app.api.admin.backups.routes import backups_bp
    from app.api.admin.settings.routes import settings_bp
    from app.api.admin.account_deletion.routes import admin_account_deletion_bp

    app.register_blueprint(auth_bp, url_prefix='/api/auth')
    app.register_blueprint(user_bp, url_prefix='/api/user')
    app.register_blueprint(admin_bp, url_prefix='/api/admin')
    app.register_blueprint(playlists_bp, url_prefix='/api/user/playlists')
    app.register_blueprint(history_bp, url_prefix='/api/user/history')
    app.register_blueprint(subscriptions_bp, url_prefix='/api/user/subscriptions')
    app.register_blueprint(sessions_bp, url_prefix='/api/user/sessions')
    app.register_blueprint(account_deletion_bp, url_prefix='/api/user/account-deletion')
    app.register_blueprint(backups_bp, url_prefix='/api/admin')
    app.register_blueprint(settings_bp, url_prefix='/api/admin/settings')
    app.register_blueprint(admin_account_deletion_bp, url_prefix='/api/admin/account-deletion')

    if os.environ.get('FLASK_ENV') != 'testing':
        start_scheduler()

    # Register CLI commands
    from . import commands
    commands.init_app(app)

    return app
