# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = 今天 { $time }
date-tomorrow-at = 明天 { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = 今天
date-yesterday = 昨天
date-this-week = 本周
date-last-week = 上周

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H时
date-format-full-weekday = %A
date-format-day-month = %-m月%-d日
date-format-day-month-year = %Y年%-m月%-d日
date-format-full-weekday-day-month = %-m月%-d日 %A
date-format-short-month = %-m月
date-format-month = %B
date-format-weekday-time = %a %H:%M
date-format-weekday-day-time = %-m月%-d日 %a %H:%M
date-format-full-day = %-m月%-d日 %A
date-format-month-year = %Y年%-m月
date-format-long = %Y年%-m月%-d日 %a %H:%M
date-format-long-seconds = %Y年%-m月%-d日 %a %H:%M:%S
