# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = tänään klo { $time }
date-tomorrow-at = huomenna klo { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Tänään
date-yesterday = Eilen
date-this-week = Tällä viikolla
date-last-week = Viime viikolla

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H.%M
date-format-time-seconds = %H.%M.%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %-d.%-m.
date-format-day-month-year = %-d.%-m.%Y
date-format-full-weekday-day-month = %A %-d.%-m.
date-format-short-month = %b
date-format-month = %B
date-format-weekday-time = %a %H.%M
date-format-weekday-day-time = %a %-d.%-m. klo %H.%M
date-format-full-day = %A %-d.%-m.
date-format-month-year = %B %Y
date-format-long = %a %-d.%-m.%Y klo %H.%M
date-format-long-seconds = %a %-d.%-m.%Y klo %H.%M.%S
