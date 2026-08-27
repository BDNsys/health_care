# user/views
import datetime
import requests as http_requests

from ninja import NinjaAPI, Schema
from ninja.errors import HttpError

from google.oauth2 import id_token
from google.auth.transport import requests as google_requests
from django.conf import settings
from users.services import generate_token
from .models import User
from .schemas import GoogleAuthIn, GooglePkceIn, TokenOut, GOOGLE_CLIENTS


user_api = NinjaAPI()
# @user_api.post("/auth/google")
# def google_auth(request,payload :GoogleAuthIn):
#   try:
#       idinfo=id_token.verify_oauth2_token(
#               payload.credential,
#               request.Request(),
#               settings.GOOGLE_CLIENT_ID
#               )
#       email=idinfo['email']
#       name= idinfo.get('name','')
#       user,created= User.objects.get_or_create(
#               username=email,
#               defaults={'email':email,'first_name':name}
#               )
#       access_token,refresh_token=generate_token(user)
#       return {
#               "success":True,
#               "access_token":access_token,
#               "refresh_token":refresh_token,
#               "user":{
#                       "id":str(user.id),
#                       "email":user.email,
#                       "name":user.first_name
#                   }
#
#               }
#   except ValueError as e:
#       return user_api.create_response(request, {"detail": str(e)}, status=400)
#


@user_api.post("/auth/google/pkce")
def google_pkce_auth(request, payload: GooglePkceIn):
    """
    PKCE Authorization Code exchange.

    The Vue frontend:
      1. Generates code_verifier + code_challenge (S256) client-side.
      2. Redirects user to Google with code_challenge in the OAuth URL.
      3. Google redirects back with ?code=...
      4. Vue POSTs { code, code_verifier, redirect_uri } here.

    This view exchanges code+verifier with Google's token endpoint,
    verifies the returned ID token, upserts the user, and returns JWTs.
    No client_secret is sent to the frontend at any point.
    """
    if payload.client_id not in GOOGLE_CLIENTS:
        raise HttpError(400, "invalid clinet id")
    client_id = payload.client_id
    client_secret = GOOGLE_CLIENTS[client_id]  # stays server-side only

    # ── Step 1: Exchange auth code + code_verifier for tokens ─────────────────
    token_data_payload = {
        "code": payload.code,
        "client_id": client_id,
        "redirect_uri": payload.redirect_uri,
        "grant_type": "authorization_code",
        "code_verifier": payload.code_verifier,  # PKCE proof
    }
    if client_secret:
        token_data_payload["client_secret"] = client_secret

    token_resp = http_requests.post(
        "https://oauth2.googleapis.com/token",
        data=token_data_payload,
        timeout=10,
    )

    if token_resp.status_code != 200:
        raise HttpError(400, f"Google token exchange failed: {token_resp.text}")

    token_data = token_resp.json()
    id_token_jwt = token_data.get("id_token")
    if not id_token_jwt:
        raise HttpError(400, "No id_token in Google response")

    # ── Step 2: Verify the ID token signature ─────────────────────────────────
    try:
        idinfo = id_token.verify_oauth2_token(
            id_token_jwt,
            google_requests.Request(),
            client_id,
        )
    except ValueError as exc:
        raise HttpError(401, f"ID token verification failed: {exc}")

    email = idinfo["email"]
    name = idinfo.get("name", "")

    # ── Step 3: Upsert user ───────────────────────────────────────────────────
    user, _ = User.objects.get_or_create(
        username=email,
        defaults={"email": email, "first_name": name},
    )
    # Sync name in case it changed
    if user.first_name != name:
        user.first_name = name
        user.save(update_fields=["first_name"])

    # ── Step 4: Mint JWTs ─────────────────────────────────────────────────────
    access_token, refresh_token = generate_token(user)
    return {
        "success": True,
        "access_token": access_token,
        "refresh_token": refresh_token,
        "user": {
            "id": str(user.id),
            "email": user.email,
            "name": user.first_name,
        },
    }
