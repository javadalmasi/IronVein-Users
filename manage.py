from app import create_app, db
from app.models import User, Playlist, Session, EmailTemplate, S3Setting, BackupInfo
from flask_migrate import Migrate

app = create_app()
migrate = Migrate(app, db)

@app.shell_context_processor
def make_shell_context():
    return {'db': db, 'User': User, 'Playlist': Playlist, 'Session': Session,
            'EmailTemplate': EmailTemplate, 'S3Setting': S3Setting, 'BackupInfo': BackupInfo}

if __name__ == '__main__':
    app.run()
