# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = За годину
scheduling-this-evening = Сьогодні ввечері
scheduling-tomorrow-morning = Завтра вранці
scheduling-monday-morning = У понеділок уранці

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Заплановано на { $when }. Не закривайте Nimbra, щоб лист надіслався.
scheduling-sample-mode = Демо-режим: нічого не заплановано.
scheduling-sample-mode-send = Демо-режим: нічого не надсилається.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = «{ $subject }» не заплановано. Лист у «Чернетках».
scheduling-sent = Запланований лист надіслано: { $subject }
scheduling-sent-now = Надіслано: { $subject }
scheduling-gone = «{ $subject }» уже немає в «Чернетках»: перевірте «Надіслані», чи лист пішов.
scheduling-not-sent = «{ $subject }» не надіслано. Він залишається запланованим, і спроба повториться в призначений час.
scheduling-maybe-sent =
    { $n ->
        [one] { $n } запланований лист, можливо, уже надіслано: перевірте «Надіслані», перш ніж надсилати знову. Лист у «Чернетках».
        [few] { $n } заплановані листи, можливо, уже надіслано: перевірте «Надіслані», перш ніж надсилати знову. Листи в «Чернетках».
        [many] { $n } запланованих листів, можливо, уже надіслано: перевірте «Надіслані», перш ніж надсилати знову. Листи в «Чернетках».
       *[other] { $n } запланованого листа, можливо, уже надіслано: перевірте «Надіслані», перш ніж надсилати знову. Листи в «Чернетках».
    }
scheduling-not-saved = Не вдалося зберегти розклад.
scheduling-not-cancelled = Не вдалося скасувати розклад.
scheduling-cancelled = Розклад скасовано. Лист у «Чернетках».
scheduling-being-sent = Лист уже надсилається.
scheduling-no-longer = Лист більше не заплановано.
scheduling-not-connected = Цей обліковий запис зараз не підключено.
# { $when } is a full date and time.
scheduling-rescheduled = Перенесено на { $when }.
scheduling-opened-draft = Цей лист заплановано на { $when }. Після ваших змін час не зміниться; «Надіслати» надішле його зараз.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Надсилання: { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Кому: { $names }
scheduling-to-nobody = Кому: (немає одержувачів)
# Its recipients are not read yet.
scheduling-to-unknown = Кому: …
scheduling-send-now = Надіслати зараз
scheduling-sending = Надсилання…
scheduling-send-it-now = Надіслати зараз
scheduling-change-time = Змінити час
scheduling-change-time-tip = Змінити час надсилання
scheduling-cancel = Скасувати розклад
scheduling-cancel-tip = Скасувати розклад: лист залишиться в «Чернетках»

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Відкласти
snooze-menu-title-send-later = Надіслати пізніше
snooze-menu-title-reschedule = Змінити час
# The button under the calendar.
snooze-menu-confirm = Відкласти
snooze-menu-confirm-send-later = Запланувати
snooze-menu-confirm-reschedule = Перенести
snooze-menu-pick-later = Виберіть пізніший час
snooze-menu-later-today = Пізніше сьогодні
snooze-menu-in-three-hours = За три години
snooze-menu-tomorrow = Завтра
snooze-menu-tomorrow-evening = Завтра ввечері
snooze-menu-this-weekend = Цими вихідними
snooze-menu-next-week = Наступного тижня
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Сьогодні, { $time }
snooze-menu-pick-date = Вибрати дату
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Лише якщо ніхто не відповість
snooze-menu-quick-times = Швидкий вибір
snooze-menu-time = Час
snooze-menu-time-placeholder = Будь-який час, напр. 16:45
snooze-menu-not-a-time = Це не час
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = П
snooze-menu-tuesday = В
snooze-menu-wednesday = С
snooze-menu-thursday = Ч
snooze-menu-friday = П
snooze-menu-saturday = С
snooze-menu-sunday = Н
