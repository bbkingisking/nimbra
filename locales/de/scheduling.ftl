# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = In einer Stunde
scheduling-this-evening = Heute Abend
scheduling-tomorrow-morning = Morgen früh
scheduling-monday-morning = Montag früh

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Geplant für { $when }. Lass Nimbra geöffnet, damit sie gesendet wird.
scheduling-sample-mode = Beispielmodus: Es wird nichts geplant.
scheduling-sample-mode-send = Beispielmodus: Es wird nichts gesendet.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = „{ $subject }“ wurde nicht geplant. Sie liegt in den Entwürfen.
scheduling-sent = Geplante Nachricht gesendet: { $subject }
scheduling-sent-now = Gesendet: { $subject }
scheduling-gone = „{ $subject }“ ist nicht mehr in den Entwürfen: Sieh unter „Gesendet“ nach, ob sie rausging.
scheduling-not-sent = „{ $subject }“ wurde nicht gesendet. Sie bleibt geplant und wird zur geplanten Zeit erneut versucht.
scheduling-maybe-sent =
    { $n ->
        [one] Eine geplante Nachricht wurde eventuell schon gesendet: Sieh unter „Gesendet“ nach, bevor du sie erneut sendest. Sie liegt in den Entwürfen.
       *[other] { $n } geplante Nachrichten wurden eventuell schon gesendet: Sieh unter „Gesendet“ nach, bevor du sie erneut sendest. Sie liegen in den Entwürfen.
    }
scheduling-not-saved = Die Planung konnte nicht gespeichert werden.
scheduling-not-cancelled = Die Planung konnte nicht aufgehoben werden.
scheduling-cancelled = Planung aufgehoben. Die Nachricht liegt in den Entwürfen.
scheduling-being-sent = Sie wird gerade gesendet.
scheduling-no-longer = Sie ist nicht mehr geplant.
scheduling-not-connected = Dieses Konto ist gerade nicht verbunden.
# { $when } is a full date and time.
scheduling-rescheduled = Neu geplant für { $when }.
scheduling-opened-draft = Diese Nachricht ist für { $when } geplant. Deine Änderungen behalten diese Zeit; „Senden“ sendet sie sofort.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Sendet { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = An: { $names }
scheduling-to-nobody = An: (keine Empfänger)
# Its recipients are not read yet.
scheduling-to-unknown = An: …
scheduling-send-now = Jetzt senden
scheduling-sending = Wird gesendet …
scheduling-send-it-now = Sofort senden
scheduling-change-time = Zeit ändern
scheduling-change-time-tip = Sendezeit ändern
scheduling-cancel = Planung aufheben
scheduling-cancel-tip = Planung aufheben: Die Nachricht bleibt in den Entwürfen

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Zurückstellen
snooze-menu-title-send-later = Später senden
snooze-menu-title-reschedule = Zeit ändern
# The button under the calendar.
snooze-menu-confirm = Zurückstellen
snooze-menu-confirm-send-later = Planen
snooze-menu-confirm-reschedule = Neu planen
snooze-menu-pick-later = Wähle eine spätere Zeit
snooze-menu-later-today = Später heute
snooze-menu-in-three-hours = In drei Stunden
snooze-menu-tomorrow = Morgen
snooze-menu-tomorrow-evening = Morgen Abend
snooze-menu-this-weekend = Dieses Wochenende
snooze-menu-next-week = Nächste Woche
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Heute, { $time }
snooze-menu-pick-date = Datum wählen
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Nur ohne Antwort
snooze-menu-quick-times = Schnellauswahl
snooze-menu-time = Uhrzeit
snooze-menu-time-placeholder = Beliebige Uhrzeit, z. B. 16:45
snooze-menu-not-a-time = Keine gültige Uhrzeit
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = M
snooze-menu-tuesday = D
snooze-menu-wednesday = M
snooze-menu-thursday = D
snooze-menu-friday = F
snooze-menu-saturday = S
snooze-menu-sunday = S
