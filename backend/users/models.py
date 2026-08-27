
from __future__ import annotations
from django.contrib.auth.models import AbstractUser, UserManager

from django.db import models
from core.models import BaseModel
import uuid
class User(AbstractUser, BaseModel):
    # Extending Django's default user
    email = models.EmailField(unique=True)

    USERNAME_FIELD = "email"
    REQUIRED_FIELDS = ["username"]
    objects = UserManager()
    @property
    def staff_member(self)->Staff |None:
        if hasattr(self,"staff_profile") and self.staff_profile.is_active:
            return self.staff_profile
        return None
    def is_organization_memeber(self,organization_id :uuid.UUID)->bool:
        staff=self.staff_member
        if not staff:
            return False
        
        return staff.organization.id==organization_id
    def is_organization_owner(self,organization_id:uuid.UUID)->bool:
        staff=self.staff_member
        if not staff:
            return False
        organization =Organization.objects.get(id=organization_id)
        return staff.email==organization.email 
    
class Organization(BaseModel):
    name = models.CharField(max_length=100)
    location = models.CharField(max_length=500, blank=True, null=True)
    email = models.EmailField(max_length=300)

    def __str__(self):
        return self.name


class Role(BaseModel):
    name = models.CharField(max_length=50, unique=True)
    description = models.TextField(blank=True, null=True)

    def __str__(self):
        return self.name


class Staff(BaseModel):
    organization = models.ForeignKey(
        Organization, on_delete=models.CASCADE, related_name="staff"
    )
    user = models.OneToOneField(
        User,
        on_delete=models.PROTECT,
        related_name="staff_profile",
        null=True,
        blank=True,
    )
    role = models.ForeignKey(Role, on_delete=models.PROTECT, related_name="staff")
    name = models.CharField(max_length=100)
    title = models.CharField(max_length=100, blank=True, null=True)
    phone = models.CharField(max_length=20, blank=True, null=True)
    email = models.EmailField(max_length=100, unique=True, blank=True, null=True)
    telegram_id = models.BigIntegerField(unique=True, null=True, blank=True)
    hire_date = models.DateField(auto_now_add=True)
    is_active = models.BooleanField(default=True)

    def __str__(self):
        return f"{self.name} - {self.title}"


# Create your models here.
