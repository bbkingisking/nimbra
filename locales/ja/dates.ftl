# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = 今日 { $time }
date-tomorrow-at = 明日 { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = 今日
date-yesterday = 昨日
date-this-week = 今週
date-last-week = 先週

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %-H時
date-format-full-weekday = %A
date-format-day-month = %-m月%-d日
date-format-day-month-year = %Y年%-m月%-d日
date-format-full-weekday-day-month = %-m月%-d日%A
date-format-short-month = %-m月
date-format-month = %-m月
date-format-weekday-time = %a %H:%M
date-format-weekday-day-time = %-m月%-d日(%a) %H:%M
date-format-full-day = %-m月%-d日%A
date-format-month-year = %Y年%-m月
date-format-long = %Y年%-m月%-d日(%a) %H:%M
date-format-long-seconds = %Y年%-m月%-d日(%a) %H:%M:%S
