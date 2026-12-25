# Read by verify.sh: the first priced app in each currency, and what they cost a year together,
# written as the savings calculator writes it. Added up apart from static/js/alternatives.js.
import json, sys, tomllib
from decimal import Decimal

apps = tomllib.load(open(sys.argv[1], "rb"), parse_float=Decimal)["app"]
first = {}
for app in apps:
    if "currency" in app:
        first.setdefault(app["currency"], app)


def year(app):
    amount = Decimal(app["year"]) if "year" in app else Decimal(app["month"]) * 12
    return f"{amount:,.0f}" if amount == amount.to_integral_value() else f"{amount:,.2f}"


signs = {"USD": "$", "EUR": "€"}
print(json.dumps({
    "names": [app["name"] for app in first.values()],
    "total": " + ".join(signs[c] + year(first[c]) for c in sorted(first, reverse=True)),
}))
