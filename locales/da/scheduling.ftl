# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Om en time
scheduling-this-evening = I aften
scheduling-tomorrow-morning = I morgen tidlig
scheduling-monday-morning = Mandag morgen

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Planlagt til { $when }. Lad Nimbra være åben, så den bliver sendt.
scheduling-sample-mode = Eksempeltilstand: intet planlægges.
scheduling-sample-mode-send = Eksempeltilstand: intet sendes.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = “{ $subject }” blev ikke planlagt. Den ligger i Kladder.
scheduling-sent = Planlagt besked sendt: { $subject }
scheduling-sent-now = Sendt: { $subject }
scheduling-gone = “{ $subject }” er ikke længere i Kladder: tjek Sendt for at se, om den blev sendt.
scheduling-not-sent = “{ $subject }” blev ikke sendt. Den forbliver planlagt og forsøges igen på sit tidspunkt.
scheduling-maybe-sent =
    { $n ->
        [one] En planlagt besked er måske allerede sendt: tjek Sendt, før du sender den igen. Den ligger i Kladder.
       *[other] { $n } planlagte beskeder er måske allerede sendt: tjek Sendt, før du sender dem igen. De ligger i Kladder.
    }
scheduling-not-saved = Planen kunne ikke gemmes.
scheduling-not-cancelled = Planen kunne ikke annulleres.
scheduling-cancelled = Planen er annulleret. Beskeden ligger i Kladder.
scheduling-being-sent = Den bliver sendt nu.
scheduling-no-longer = Den er ikke længere planlagt.
scheduling-not-connected = Denne konto er ikke forbundet lige nu.
# { $when } is a full date and time.
scheduling-rescheduled = Flyttet til { $when }.
scheduling-opened-draft = Denne besked er planlagt til { $when }. Dine rettelser beholder det tidspunkt; Send sender den nu.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Sendes { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Til: { $names }
scheduling-to-nobody = Til: (ingen modtagere)
# Its recipients are not read yet.
scheduling-to-unknown = Til: …
scheduling-send-now = Send nu
scheduling-sending = Sender…
scheduling-send-it-now = Send den nu
scheduling-change-time = Skift tidspunkt
scheduling-change-time-tip = Skift, hvornår den sendes
scheduling-cancel = Annuller plan
scheduling-cancel-tip = Annuller plan: den bliver i Kladder

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Udsæt
snooze-menu-title-send-later = Send senere
snooze-menu-title-reschedule = Skift tidspunkt
# The button under the calendar.
snooze-menu-confirm = Udsæt
snooze-menu-confirm-send-later = Planlæg
snooze-menu-confirm-reschedule = Flyt
snooze-menu-pick-later = Vælg et senere tidspunkt
snooze-menu-later-today = Senere i dag
snooze-menu-in-three-hours = Om tre timer
snooze-menu-tomorrow = I morgen
snooze-menu-tomorrow-evening = I morgen aften
snooze-menu-this-weekend = Denne weekend
snooze-menu-next-week = Næste uge
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = I dag, { $time }
snooze-menu-pick-date = Vælg en dato
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Kun hvis ingen svarer
snooze-menu-quick-times = Hurtige tidspunkter
snooze-menu-time = Tidspunkt
snooze-menu-time-placeholder = Et vilkårligt tidspunkt, f.eks. 16:45
snooze-menu-not-a-time = Ikke et tidspunkt
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = M
snooze-menu-tuesday = T
snooze-menu-wednesday = O
snooze-menu-thursday = T
snooze-menu-friday = F
snooze-menu-saturday = L
snooze-menu-sunday = S
