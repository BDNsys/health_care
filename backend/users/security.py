from typing import Any, Optional
from django.http import HttpRequest
from .models import User 
from config  import settings
from ninja.security import HttpBearer
import jwt


class JWTAuth(HttpBearer):
    def authenticate(self, request: HttpRequest, token: str) -> Optional[Any]:
        try:
            payload=jwt.decode(token,settings.JWT_SECRET,algorithms=["HS256"])
            user=User.objects.get(id=payload["user_id"],is_active=True)
            request.user=user
            return user
        except Exception:
            return None
        #return super().authenticate(request, token)
