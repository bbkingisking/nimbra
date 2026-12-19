# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = bugün { $time }
date-tomorrow-at = yarın { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Bugün
date-yesterday = Dün
date-this-week = Bu hafta
date-last-week = Geçen hafta

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %-d %b
date-format-day-month-year = %-d %b %Y
date-format-full-weekday-day-month = %-d %b %A
date-format-short-month = %b
date-format-month = %B
date-format-weekday-time = %a %H:%M
date-format-weekday-day-time = %-d %b %a, %H:%M
date-format-full-day = %-d %B %A
date-format-month-year = %B %Y
date-format-long = %-d %b %Y %a, %H:%M
date-format-long-seconds = %-d %b %Y %a, %H:%M:%S
