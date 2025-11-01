import click
from flask.cli import with_appcontext
from .models import db, User
import argon2
import os

ph = argon2.PasswordHasher()

@click.command('create-admin')
@with_appcontext
def create_admin_command():
    """Creates a default admin user from environment variables."""
    admin_email = os.environ.get('ADMIN_EMAIL')
    admin_password = os.environ.get('ADMIN_PASSWORD')

    if not all([admin_email, admin_password]):
        click.echo('ADMIN_EMAIL and ADMIN_PASSWORD environment variables must be set.')
        return

    if User.query.filter_by(email=admin_email).first():
        click.echo(f'Admin user with email {admin_email} already exists.')
        return

    password_hash = ph.hash(admin_password)

    admin_user = User(
        first_name='Admin',
        last_name='User',
        email=admin_email,
        password_hash=password_hash,
        role='admin',
        is_verified=True,
        is_active=True
    )
    db.session.add(admin_user)
    db.session.commit()
    click.echo(f'Admin user {admin_email} created successfully.')

def init_app(app):
    app.cli.add_command(create_admin_command)
