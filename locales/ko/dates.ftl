# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = 오늘 { $time }
date-tomorrow-at = 내일 { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = 오늘
date-yesterday = 어제
date-this-week = 이번 주
date-last-week = 지난주

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H시
date-format-full-weekday = %A
date-format-day-month = %-m월 %-d일
date-format-day-month-year = %Y년 %-m월 %-d일
date-format-full-weekday-day-month = %-m월 %-d일 %A
date-format-short-month = %-m월
date-format-month = %B
date-format-weekday-time = %a %H:%M
date-format-weekday-day-time = %-m월 %-d일 (%a) %H:%M
date-format-full-day = %-m월 %-d일 %A
date-format-month-year = %Y년 %B
date-format-long = %Y년 %-m월 %-d일 (%a) %H:%M
date-format-long-seconds = %Y년 %-m월 %-d일 (%a) %H:%M:%S
