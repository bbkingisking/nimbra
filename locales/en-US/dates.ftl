# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = today at { $time }
date-tomorrow-at = tomorrow at { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Today
date-yesterday = Yesterday
date-this-week = This week
date-last-week = Last week

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %b %-d
date-format-day-month-year = %b %-d, %Y
date-format-full-weekday-day-month = %A, %b %-d
date-format-short-month = %b
date-format-month = %B
date-format-weekday-time = %a, %H:%M
date-format-weekday-day-time = %a, %b %-d, %H:%M
date-format-full-day = %A, %B %-d
date-format-month-year = %B %Y
date-format-long = %a, %b %-d, %Y, %H:%M
date-format-long-seconds = %a, %b %-d, %Y, %H:%M:%S
