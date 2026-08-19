from django.db import models
from core.models import BaseModel


class Gender(models.TextChoices):
    MALE = "male", "Male"
    FEMALE = "female", "Female"
    OTHER = "other", "Other"


class Patient(BaseModel):
    organization = models.ForeignKey(
        "accounts.Organization", on_delete=models.CASCADE, related_name="patients"
    )
    user = models.OneToOneField(
        "accounts.User",
        on_delete=models.SET_NULL,
        null=True,
        blank=True,
        related_name="patient_profile",
    )
    name = models.CharField(max_length=100)
    gender = models.CharField(
        max_length=10, choices=Gender.choices, blank=True, null=True
    )
    birth_date = models.DateField(null=True, blank=True)
    phone = models.CharField(max_length=20, blank=True, null=True)
    email = models.EmailField(max_length=100, blank=True, null=True)
    address = models.TextField(blank=True, null=True)
    emergency_contact_name = models.CharField(max_length=100, blank=True, null=True)
    emergency_contact_phone = models.CharField(max_length=20, blank=True, null=True)
    insurance_provider = models.CharField(max_length=100, blank=True, null=True)
    insurance_policy_number = models.CharField(max_length=50, blank=True, null=True)
    registered_at = models.DateField(auto_now_add=True)
    is_active = models.BooleanField(default=True)

    class Meta:
        constraints = [
            models.UniqueConstraint(
                fields=["organization", "email"], name="unique_patient_email_per_org"
            )
        ]

    # constraints = [
    #   models.UniqueConstraint(fields=['organization', 'email'], name='unique_patient_email_per_org')
    # ]

    def __str__(self):
        return self.name


class PatientHistory(BaseModel):
    patient = models.OneToOneField(
        Patient, on_delete=models.CASCADE, related_name="history"
    )

    # Medical
    allergies = models.TextField(blank=True, null=True)
    chronic_conditions = models.TextField(blank=True, null=True)
    medications = models.TextField(blank=True, null=True)
    bleeding_disorders = models.BooleanField(default=False)
    pregnancy = models.BooleanField(default=False)
    pregnancy_weeks = models.PositiveIntegerField(null=True, blank=True)

    # Dental
    previous_treatments = models.TextField(blank=True, null=True)
    last_visit_date = models.DateField(null=True, blank=True)
    next_recall_date = models.DateField(null=True, blank=True)
    reason_for_visit = models.TextField(blank=True, null=True)
    tooth_chart = models.JSONField(default=dict, blank=True)

    # Risk Factors
    smoker = models.BooleanField(default=False)
    bruxism = models.BooleanField(default=False)
    gum_disease_history = models.BooleanField(default=False)

    notes = models.TextField(blank=True, null=True)
    created_by = models.ForeignKey(
        "accounts.Staff", on_delete=models.SET_NULL, null=True, blank=True
    )

    def __str__(self):
        return f"Medical History - {self.patient.name}"


# Create your models here.
