# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Через час
scheduling-this-evening = Сегодня вечером
scheduling-tomorrow-morning = Завтра утром
scheduling-monday-morning = В понедельник утром

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Запланировано: { $when }. Не закрывайте Nimbra, чтобы письмо ушло.
scheduling-sample-mode = Деморежим: ничего не планируется.
scheduling-sample-mode-send = Деморежим: ничего не отправляется.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = Письмо «{ $subject }» не запланировано. Оно в черновиках.
scheduling-sent = Запланированное письмо отправлено: { $subject }
scheduling-sent-now = Отправлено: { $subject }
scheduling-gone = Письма «{ $subject }» больше нет в черновиках: проверьте «Отправленные», ушло ли оно.
scheduling-not-sent = Письмо «{ $subject }» не отправлено. Оно остаётся запланированным, и отправка повторится в назначенное время.
scheduling-maybe-sent =
    { $n ->
        [one] { $n } запланированное письмо, возможно, уже отправлено: проверьте «Отправленные», прежде чем отправлять его снова. Оно в черновиках.
        [few] { $n } запланированных письма, возможно, уже отправлены: проверьте «Отправленные», прежде чем отправлять их снова. Они в черновиках.
        [many] { $n } запланированных писем, возможно, уже отправлены: проверьте «Отправленные», прежде чем отправлять их снова. Они в черновиках.
       *[other] { $n } запланированного письма, возможно, уже отправлены: проверьте «Отправленные», прежде чем отправлять их снова. Они в черновиках.
    }
scheduling-not-saved = Не удалось сохранить расписание.
scheduling-not-cancelled = Не удалось отменить расписание.
scheduling-cancelled = Отправка отменена. Письмо в черновиках.
scheduling-being-sent = Письмо отправляется прямо сейчас.
scheduling-no-longer = Письмо больше не запланировано.
scheduling-not-connected = Этот аккаунт сейчас не подключён.
# { $when } is a full date and time.
scheduling-rescheduled = Перенесено: { $when }.
scheduling-opened-draft = Это письмо запланировано: { $when }. Правки сохраняют это время; «Отправить» отправит его сейчас.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Отправка: { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Кому: { $names }
scheduling-to-nobody = Кому: (нет получателей)
# Its recipients are not read yet.
scheduling-to-unknown = Кому: …
scheduling-send-now = Отправить сейчас
scheduling-sending = Отправка…
scheduling-send-it-now = Отправить сейчас
scheduling-change-time = Изменить время
scheduling-change-time-tip = Изменить время отправки
scheduling-cancel = Отменить отправку
scheduling-cancel-tip = Отменить отправку: письмо останется в черновиках

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Отложить
snooze-menu-title-send-later = Отправить позже
snooze-menu-title-reschedule = Изменить время
# The button under the calendar.
snooze-menu-confirm = Отложить
snooze-menu-confirm-send-later = Запланировать
snooze-menu-confirm-reschedule = Перенести
snooze-menu-pick-later = Выберите более позднее время
snooze-menu-later-today = Сегодня позже
snooze-menu-in-three-hours = Через три часа
snooze-menu-tomorrow = Завтра
snooze-menu-tomorrow-evening = Завтра вечером
snooze-menu-this-weekend = В эти выходные
snooze-menu-next-week = На следующей неделе
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Сегодня, { $time }
snooze-menu-pick-date = Выбрать дату
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Только если никто не ответит
snooze-menu-quick-times = Быстрый выбор
snooze-menu-time = Время
snooze-menu-time-placeholder = Любое время, например 16:45
snooze-menu-not-a-time = Это не время
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = Пн
snooze-menu-tuesday = Вт
snooze-menu-wednesday = Ср
snooze-menu-thursday = Чт
snooze-menu-friday = Пт
snooze-menu-saturday = Сб
snooze-menu-sunday = Вс
