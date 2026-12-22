# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Tunnin päästä
scheduling-this-evening = Tänä iltana
scheduling-tomorrow-morning = Huomenna aamulla
scheduling-monday-morning = Maanantaiaamuna

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Ajastettu: { $when }. Pidä Nimbra auki, jotta viesti lähtee.
scheduling-sample-mode = Esittelytila: mitään ei ajasteta.
scheduling-sample-mode-send = Esittelytila: mitään ei lähetetä.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = Viestiä ”{ $subject }” ei ajastettu. Se on luonnoksissa.
scheduling-sent = Ajastettu viesti lähetetty: { $subject }
scheduling-sent-now = Lähetetty: { $subject }
scheduling-gone = ”{ $subject }” ei ole enää luonnoksissa: katso Lähetetyistä, lähtikö se.
scheduling-not-sent = Viestiä ”{ $subject }” ei lähetetty. Se pysyy ajastettuna, ja sitä yritetään uudelleen ajallaan.
scheduling-maybe-sent =
    { $n ->
        [one] Ajastettu viesti on ehkä jo lähetetty: tarkista Lähetetyt ennen kuin lähetät sen uudelleen. Se on luonnoksissa.
       *[other] { $n } ajastettua viestiä on ehkä jo lähetetty: tarkista Lähetetyt ennen kuin lähetät ne uudelleen. Ne ovat luonnoksissa.
    }
scheduling-not-saved = Ajastusta ei voitu tallentaa.
scheduling-not-cancelled = Ajastusta ei voitu perua.
scheduling-cancelled = Ajastus peruttu. Viesti on luonnoksissa.
scheduling-being-sent = Viestiä lähetetään nyt.
scheduling-no-longer = Viesti ei ole enää ajastettu.
scheduling-not-connected = Tämä tili ei ole nyt yhdistettynä.
# { $when } is a full date and time.
scheduling-rescheduled = Ajastettu uudelleen: { $when }.
scheduling-opened-draft = Tämä viesti on ajastettu: { $when }. Muokkauksesi säilyttävät ajan. Lähetä lähettää sen heti.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Lähtee { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Vastaanottaja: { $names }
scheduling-to-nobody = Vastaanottaja: (ei vastaanottajia)
# Its recipients are not read yet.
scheduling-to-unknown = Vastaanottaja: …
scheduling-send-now = Lähetä nyt
scheduling-sending = Lähetetään…
scheduling-send-it-now = Lähetä heti
scheduling-change-time = Muuta aikaa
scheduling-change-time-tip = Muuta lähetysaikaa
scheduling-cancel = Peru ajastus
scheduling-cancel-tip = Peru ajastus: viesti jää luonnoksiin

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Torkuta
snooze-menu-title-send-later = Lähetä myöhemmin
snooze-menu-title-reschedule = Muuta aikaa
# The button under the calendar.
snooze-menu-confirm = Torkuta
snooze-menu-confirm-send-later = Ajasta
snooze-menu-confirm-reschedule = Ajasta uudelleen
snooze-menu-pick-later = Valitse myöhäisempi aika
snooze-menu-later-today = Myöhemmin tänään
snooze-menu-in-three-hours = Kolmen tunnin päästä
snooze-menu-tomorrow = Huomenna
snooze-menu-tomorrow-evening = Huomenna illalla
snooze-menu-this-weekend = Tänä viikonloppuna
snooze-menu-next-week = Ensi viikolla
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Tänään klo { $time }
snooze-menu-pick-date = Valitse päivä
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Vain jos kukaan ei vastaa
snooze-menu-quick-times = Pikavalinnat
snooze-menu-time = Aika
snooze-menu-time-placeholder = Mikä tahansa aika, esim. 16.45
snooze-menu-not-a-time = Ei kelvollinen aika
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = M
snooze-menu-tuesday = T
snooze-menu-wednesday = K
snooze-menu-thursday = T
snooze-menu-friday = P
snooze-menu-saturday = L
snooze-menu-sunday = S
