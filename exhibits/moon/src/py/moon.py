import math
from datetime import datetime, timezone, timedelta


def _julian_day(dt: datetime) -> float:
    """Convert a UTC datetime to Julian Day."""
    year, month, day = dt.year, dt.month, dt.day
    if month <= 2:
        year -= 1
        month += 12
    A = year // 100
    B = 2 - A + A // 4
    jd = int(365.25 * (year + 4716)) \
        + int(30.6001 * (month + 1)) \
        + day + B - 1524.5
    # Add fractional day from hour/minute/second
    jd += (dt.hour + dt.minute / 60 + dt.second / 3600) / 24
    return jd


def _moon_age(jd: float) -> float:
    """Return the Moon's age in days (0‑29.53)."""
    # Known new‑moon reference: 2000‑01‑06 18:14 UT (JD 2451549.26)
    known_new_moon_jd = 2451550.1  # close enough for our purposes
    synodic_month = 29.53058867   # average length of a lunar cycle
    # Days since known new moon
    days = jd - known_new_moon_jd
    # Reduce modulo the synodic month
    age = days % synodic_month
    return age


phase_icons: dict[str, str] = {
    "New Moon": "🌑",
    "Waxing Crescent": "🌒",
    "First Quarter": "🌓",
    "Waxing Gibbous": "🌔",
    "Full": "🌕",
    "Waning Gibbous": "🌖",
    "Last Quarter": "🌗",
    "Waning Crescent": "🌘"
}


def current_moon_phase() -> str:
    now = datetime.now(timezone.utc)
    jd = _julian_day(now)
    age = _moon_age(jd)

    # Phase naming (same thresholds as the Astral example)
    if age < 1.0:
        return "New Moon"
    elif age < 6.38:
        return "Waxing Crescent"
    elif age < 8.38:
        return "First Quarter"
    elif age < 13.76:
        return "Waxing Gibbous"
    elif age < 15.76:
        return "Full Moon"
    elif age < 21.14:
        return "Waning Gibbous"
    elif age < 23.14:
        return "Last Quarter"
    else:
        return "Waning Crescent"


if __name__ == "__main__":
    p = current_moon_phase()
    i = phase_icons[p]

    # print("Current Moon phase:", p, i)
    print(i)
