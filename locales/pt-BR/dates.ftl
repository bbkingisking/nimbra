# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = hoje às { $time }
date-tomorrow-at = amanhã às { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Hoje
date-yesterday = Ontem
date-this-week = Esta semana
date-last-week = Semana passada

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %-d de %b
date-format-day-month-year = %-d de %b de %Y
date-format-full-weekday-day-month = %A, %-d de %b
date-format-short-month = %b
date-format-month = %B
date-format-weekday-time = %a, %H:%M
date-format-weekday-day-time = %a, %-d de %b, %H:%M
date-format-full-day = %A, %-d de %B
date-format-month-year = %B de %Y
date-format-long = %a, %-d de %b de %Y, %H:%M
date-format-long-seconds = %a, %-d de %b de %Y, %H:%M:%S
