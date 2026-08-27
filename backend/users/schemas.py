from datetime import date, datetime
from typing import Optional
from django.conf import settings
from ninja import Schema
from pydantic import EmailStr
import uuid

from pydantic_core.core_schema import NoneSchema, str_schema


class OrganizationIn(Schema):
    name: str
    location: Optional[str] = None
    email: EmailStr


class OrganizationOut(Schema):
    id: uuid.UUID
    name: str
    location: Optional[str] = None
    email: str
    created_at: datetime
    updated_at: datetime


class RoleOut(Schema):
    id: uuid.UUID
    name: str
    description: Optional[str] = None
    created_at: datetime
    updated_at: datetime


class UserCreateIn(Schema):
    username: str
    email: EmailStr
    password: str


class UserOut(Schema):
    id: uuid.UUID
    username: str
    email: EmailStr
    password: str
    created_at: datetime
    updated_at: datetime


class GoogleAuthIn(Schema):
    """Google One Tap – receives the credential (ID token) directly."""

    credential: str


GOOGLE_CLIENTS = {
    settings.GOOGLE_CLIENT_ID: settings.GOOGLE_CLIENT_SECRET,
    settings.GOOGLE_CLIENT_ID_MOBILE: None,
    settings.GOOGLE_CLIENT_ID_DESKTOP: None,
}


class GooglePkceIn(Schema):
    """PKCE Authorization Code flow – code + verifier sent from Vue frontend."""

    code: str
    code_verifier: str
    redirect_uri: str
    client_id: str


class TokenOut(Schema):
    access_token: str
    refresh_token: str
    token_type: str = "bearer"


class StaffIn(Schema):
    organization_id: uuid.UUID
    role_id: uuid.UUID
    user_id: uuid.UUID
    name: str
    title: Optional[str] = None
    phone: Optional[str] = None
    telegram_id: Optional[int] = None


class StaffOut(Schema):
    organization_id: uuid.UUID
    role_id: uuid.UUID
    user_id: uuid.UUID
    name: str
    title: Optional[str] = None
    phone: Optional[str] = None
    telegram_id: Optional[int] = None

    created_at: datetime
    updated_at: datetime
