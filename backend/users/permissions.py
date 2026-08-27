


import uuid

from django.http import HttpRequest, 
from ninja.errors import HttpError


def check_is_autheticated(request:HttpRequest):
    """ Ensure Logged in"""
    if not request.user or not request.user.is_authenticated:
        raise HttpError(401,"authentication required")
    return request.user

def check_org_member(request: HttpRequest,organization_id: uuid.UUID):
    """ Ensure user belongs to an organization """
    user=check_is_autheticated(request)
    if not user.is_organization_member(organization_id):
        raise HttpError(403,"Access denied : not a member of this organization")
    return user
        
def check_org_owner(request: HttpRequest,organization_id: uuid.UUID):
    """ Ensure user belongs to an organization """
    user=check_is_autheticated(request)
    if not user.is_organization_owner(organization_id):
        raise HttpError(403,"Access denied : not an owner of this organization")
    return user
