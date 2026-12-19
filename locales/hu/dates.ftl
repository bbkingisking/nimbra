# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = ma { $time }
date-tomorrow-at = holnap { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Ma
date-yesterday = Tegnap
date-this-week = Ezen a héten
date-last-week = Múlt héten

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %b %-d.
date-format-day-month-year = %Y. %b %-d.
date-format-full-weekday-day-month = %b %-d., %A
date-format-short-month = %b
date-format-month = %B
date-format-weekday-time = %a %H:%M
date-format-weekday-day-time = %b %-d., %a %H:%M
date-format-full-day = %B %-d., %A
date-format-month-year = %Y. %B
date-format-long = %Y. %b %-d., %a %H:%M
date-format-long-seconds = %Y. %b %-d., %a %H:%M:%S
