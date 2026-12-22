# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Za hodinu
scheduling-this-evening = Dnes večer
scheduling-tomorrow-morning = Zítra ráno
scheduling-monday-morning = V pondělí ráno

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Naplánováno na { $when }. Nech Nimbru otevřenou, aby se zpráva odeslala.
scheduling-sample-mode = Ukázkový režim: nic se nenaplánuje.
scheduling-sample-mode-send = Ukázkový režim: nic se neodešle.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = „{ $subject }“ se nenaplánovalo. Je v konceptech.
scheduling-sent = Naplánovaná zpráva odeslána: { $subject }
scheduling-sent-now = Odesláno: { $subject }
scheduling-gone = „{ $subject }“ už v konceptech není: v Odeslaných zjistíš, jestli odešlo.
scheduling-not-sent = „{ $subject }“ se neodeslalo. Zůstává naplánované a v daný čas se zkusí znovu.
scheduling-maybe-sent =
    { $n ->
        [one] Naplánovaná zpráva už možná odešla: než ji pošleš znovu, zkontroluj Odeslané. Je v konceptech.
        [few] { $n } naplánované zprávy už možná odešly: než je pošleš znovu, zkontroluj Odeslané. Jsou v konceptech.
        [many] { $n } naplánované zprávy už možná odešly: než je pošleš znovu, zkontroluj Odeslané. Jsou v konceptech.
       *[other] { $n } naplánovaných zpráv už možná odešlo: než je pošleš znovu, zkontroluj Odeslané. Jsou v konceptech.
    }
scheduling-not-saved = Plán nešlo uložit.
scheduling-not-cancelled = Plán nešlo zrušit.
scheduling-cancelled = Plán zrušen. Zpráva je v konceptech.
scheduling-being-sent = Právě se odesílá.
scheduling-no-longer = Už není naplánováno.
scheduling-not-connected = Tento účet teď není připojený.
# { $when } is a full date and time.
scheduling-rescheduled = Přeplánováno na { $when }.
scheduling-opened-draft = Tato zpráva je naplánovaná na { $when }. Úpravy tento čas zachovají; Odeslat ji odešle hned.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Odešle se { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Komu: { $names }
scheduling-to-nobody = Komu: (žádní příjemci)
# Its recipients are not read yet.
scheduling-to-unknown = Komu: …
scheduling-send-now = Odeslat hned
scheduling-sending = Odesílání…
scheduling-send-it-now = Odeslat ji hned
scheduling-change-time = Změnit čas
scheduling-change-time-tip = Změnit, kdy se odešle
scheduling-cancel = Zrušit plán
scheduling-cancel-tip = Zrušit plán: zůstane v konceptech

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Odložit
snooze-menu-title-send-later = Odeslat později
snooze-menu-title-reschedule = Změnit čas
# The button under the calendar.
snooze-menu-confirm = Odložit
snooze-menu-confirm-send-later = Naplánovat
snooze-menu-confirm-reschedule = Přeplánovat
snooze-menu-pick-later = Vyber pozdější čas
snooze-menu-later-today = Později dnes
snooze-menu-in-three-hours = Za tři hodiny
snooze-menu-tomorrow = Zítra
snooze-menu-tomorrow-evening = Zítra večer
snooze-menu-this-weekend = Tento víkend
snooze-menu-next-week = Příští týden
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Dnes, { $time }
snooze-menu-pick-date = Vybrat datum
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Jen pokud nikdo neodpoví
snooze-menu-quick-times = Rychlé volby
snooze-menu-time = Čas
snooze-menu-time-placeholder = Libovolný čas, např. 16:45
snooze-menu-not-a-time = Neplatný čas
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = P
snooze-menu-tuesday = Ú
snooze-menu-wednesday = S
snooze-menu-thursday = Č
snooze-menu-friday = P
snooze-menu-saturday = S
snooze-menu-sunday = N
