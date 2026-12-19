# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = сегодня в { $time }
date-tomorrow-at = завтра в { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Сегодня
date-yesterday = Вчера
date-this-week = На этой неделе
date-last-week = На прошлой неделе

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %-d %b
date-format-day-month-year = %-d %b %Y
date-format-full-weekday-day-month = %A, %-d %b
date-format-short-month = %b
date-format-month = %b
date-format-weekday-time = %a, %H:%M
date-format-weekday-day-time = %a, %-d %b, %H:%M
date-format-full-day = %A, %-d %B
date-format-month-year = %b %Y
date-format-long = %a, %-d %b %Y, %H:%M
date-format-long-seconds = %a, %-d %b %Y, %H:%M:%S
