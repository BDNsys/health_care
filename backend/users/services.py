import datetime

from config import settings
from .models import User

import jwt

def generate_token(user :User)->tuple[str,str]:
    """Generate an access token for a user"""
    user_id_str = str(user.id)
    access_payload={
            "user_id": user_id_str,
            "email": user.email,
            "exp":datetime.datetime.now(datetime.UTC)+datetime.timedelta(minutes=15),
            "iat":datetime.datetime.now(datetime.UTC),
            }
    refresh_payload={

            "user_id": user_id_str,
            "exp":datetime.datetime.now(datetime.UTC)+datetime.timedelta(days=7),
            "iat":datetime.datetime.now(datetime.UTC),

            }

    access_token=jwt.encode(access_payload,settings.JWT_SECRET)
    refresh_token=jwt.encode(refresh_payload,settings.JWT_SECRET)
    return access_token, refresh_token
