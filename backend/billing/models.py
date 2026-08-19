from django.db import models
from django.db.models import F
from core.models import BaseModel


class BillStatus(models.TextChoices):
    DRAFT = "draft", "Draft"
    ISSUED = "issued", "Issued"
    PAID = "paid", "Paid"
    OVERDUE = "overdue", "Overdue"
    VOID = "void", "Void"


class Bill(BaseModel):
    organization = models.ForeignKey(
        "accounts.Organization", on_delete=models.CASCADE, related_name="bills"
    )
    patient = models.ForeignKey(
        "patients.Patient", on_delete=models.CASCADE, related_name="bills"
    )
    session = models.ForeignKey(
        "clinical.Session",
        on_delete=models.SET_NULL,
        null=True,
        blank=True,
        related_name="bills",
    )
    bill_number = models.CharField(max_length=50)
    issue_date = models.DateField(auto_now_add=True)
    due_date = models.DateField(null=True, blank=True)

    subtotal = models.DecimalField(max_digits=10, decimal_places=2, default=0.00)
    tax = models.DecimalField(max_digits=10, decimal_places=2, default=0.00)
    discount_total = models.DecimalField(max_digits=10, decimal_places=2, default=0.00)

    # Django 5.0+: Database-computed field
    total = models.GeneratedField(
        expression=F("subtotal") + F("tax") - F("discount_total"),
        output_field=models.DecimalField(max_digits=10, decimal_places=2),
        db_persist=True,
    )

    status = models.CharField(
        max_length=20, choices=BillStatus.choices, default=BillStatus.DRAFT
    )
    payment_method = models.CharField(max_length=30, blank=True, null=True)
    payment_date = models.DateField(null=True, blank=True)
    notes = models.TextField(blank=True, null=True)
    created_by = models.ForeignKey(
        "accounts.Staff", on_delete=models.SET_NULL, null=True, blank=True
    )

    class Meta:
        constraints = [
            models.UniqueConstraint(
                fields=["organization", "bill_number"],
                name="unique_bill_number_per_org",
            )
        ]


class BillItem(BaseModel):
    bill = models.ForeignKey(Bill, on_delete=models.CASCADE, related_name="items")
    treatment = models.ForeignKey(
        "clinical.Treatment", on_delete=models.SET_NULL, null=True, blank=True
    )
    description = models.CharField(max_length=200)
    quantity = models.PositiveIntegerField()
    unit_price = models.DecimalField(max_digits=10, decimal_places=2)
    discount = models.DecimalField(max_digits=10, decimal_places=2, default=0.00)

    total = models.GeneratedField(
        expression=(F("quantity") * F("unit_price")) - F("discount"),
        output_field=models.DecimalField(max_digits=10, decimal_places=2),
        db_persist=True,
    )


# Create your models here.
