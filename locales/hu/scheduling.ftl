# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Egy óra múlva
scheduling-this-evening = Ma este
scheduling-tomorrow-morning = Holnap reggel
scheduling-monday-morning = Hétfő reggel

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Ütemezve: { $when }. A küldéshez hagyja nyitva a Nimbrát.
scheduling-sample-mode = Mintamód: semmi sem lesz ütemezve.
scheduling-sample-mode-send = Mintamód: semmi sem lesz elküldve.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = Nincs ütemezve: „{ $subject }”. A Piszkozatokban van.
scheduling-sent = Ütemezett üzenet elküldve: { $subject }
scheduling-sent-now = Elküldve: { $subject }
scheduling-gone = Már nincs a Piszkozatokban: „{ $subject }”. Az Elküldött mappában nézze meg, hogy elment-e.
scheduling-not-sent = Nincs elküldve: „{ $subject }”. Ütemezve marad, és a megadott időpontban újra megpróbáljuk.
scheduling-maybe-sent =
    { $n ->
        [one] Lehet, hogy egy ütemezett üzenet már elment. Újraküldés előtt nézze meg az Elküldött mappát. A Piszkozatokban van.
       *[other] Lehet, hogy { $n } ütemezett üzenet már elment. Újraküldés előtt nézze meg az Elküldött mappát. A Piszkozatokban vannak.
    }
scheduling-not-saved = Az ütemezést nem sikerült menteni.
scheduling-not-cancelled = Az ütemezést nem sikerült visszavonni.
scheduling-cancelled = Ütemezés visszavonva. A Piszkozatokban van.
scheduling-being-sent = Éppen most megy el.
scheduling-no-longer = Már nincs ütemezve.
scheduling-not-connected = Ez a fiók most nincs csatlakoztatva.
# { $when } is a full date and time.
scheduling-rescheduled = Átütemezve: { $when }.
scheduling-opened-draft = Ez az üzenet erre van ütemezve: { $when }. A módosítások megtartják ezt az időpontot; a Küldés most elküldi.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Küldés: { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Címzett: { $names }
scheduling-to-nobody = Címzett: (nincs címzett)
# Its recipients are not read yet.
scheduling-to-unknown = Címzett: …
scheduling-send-now = Küldés most
scheduling-sending = Küldés…
scheduling-send-it-now = Küldés azonnal
scheduling-change-time = Időpont módosítása
scheduling-change-time-tip = A küldés időpontjának módosítása
scheduling-cancel = Ütemezés visszavonása
scheduling-cancel-tip = Ütemezés visszavonása: a Piszkozatokban marad

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Halasztás
snooze-menu-title-send-later = Küldés később
snooze-menu-title-reschedule = Időpont módosítása
# The button under the calendar.
snooze-menu-confirm = Halasztás
snooze-menu-confirm-send-later = Ütemezés
snooze-menu-confirm-reschedule = Átütemezés
snooze-menu-pick-later = Válasszon későbbi időpontot
snooze-menu-later-today = Ma később
snooze-menu-in-three-hours = Három óra múlva
snooze-menu-tomorrow = Holnap
snooze-menu-tomorrow-evening = Holnap este
snooze-menu-this-weekend = Ezen a hétvégén
snooze-menu-next-week = Jövő héten
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Ma, { $time }
snooze-menu-pick-date = Dátum választása
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Csak ha senki sem válaszol
snooze-menu-quick-times = Gyors időpontok
snooze-menu-time = Időpont
snooze-menu-time-placeholder = Bármilyen időpont, pl. 16:45
snooze-menu-not-a-time = Nem időpont
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = H
snooze-menu-tuesday = K
snooze-menu-wednesday = Sz
snooze-menu-thursday = Cs
snooze-menu-friday = P
snooze-menu-saturday = Sz
snooze-menu-sunday = V
