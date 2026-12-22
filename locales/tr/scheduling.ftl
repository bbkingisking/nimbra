# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Bir saat sonra
scheduling-this-evening = Bu akşam
scheduling-tomorrow-morning = Yarın sabah
scheduling-monday-morning = Pazartesi sabahı

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Planlandı: { $when }. Gönderilmesi için Nimbra’yı açık tutun.
scheduling-sample-mode = Örnek mod: hiçbir şey planlanmaz.
scheduling-sample-mode-send = Örnek mod: hiçbir şey gönderilmez.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = “{ $subject }” planlanmadı. Taslaklarda duruyor.
scheduling-sent = Planlanan ileti gönderildi: { $subject }
scheduling-sent-now = Gönderildi: { $subject }
scheduling-gone = “{ $subject }” artık Taslaklarda değil: gidip gitmediğini görmek için Gönderilenler’e bakın.
scheduling-not-sent = “{ $subject }” gönderilmedi. Planlı kalır ve zamanı gelince yeniden denenir.
scheduling-maybe-sent =
    { $n ->
        [one] Planlanan bir ileti gönderilmiş olabilir: yeniden göndermeden önce Gönderilenler’e bakın. Taslaklarda duruyor.
       *[other] Planlanan { $n } ileti gönderilmiş olabilir: yeniden göndermeden önce Gönderilenler’e bakın. Taslaklarda duruyorlar.
    }
scheduling-not-saved = Plan kaydedilemedi.
scheduling-not-cancelled = Plan iptal edilemedi.
scheduling-cancelled = Plan iptal edildi. İleti Taslaklarda.
scheduling-being-sent = Şu anda gönderiliyor.
scheduling-no-longer = Artık planlı değil.
scheduling-not-connected = Bu hesap şu anda bağlı değil.
# { $when } is a full date and time.
scheduling-rescheduled = Yeniden planlandı: { $when }.
scheduling-opened-draft = Bu ileti şu zamana planlandı: { $when }. Düzenlemeleriniz bu zamanı korur; Gönder şimdi gönderir.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Gönderim: { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Kime: { $names }
scheduling-to-nobody = Kime: (alıcı yok)
# Its recipients are not read yet.
scheduling-to-unknown = Kime: …
scheduling-send-now = Şimdi gönder
scheduling-sending = Gönderiliyor…
scheduling-send-it-now = Hemen gönder
scheduling-change-time = Zamanı değiştir
scheduling-change-time-tip = Gönderim zamanını değiştir
scheduling-cancel = Planı iptal et
scheduling-cancel-tip = Planı iptal et: Taslaklarda kalır

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Ertele
snooze-menu-title-send-later = Daha sonra gönder
snooze-menu-title-reschedule = Zamanı değiştir
# The button under the calendar.
snooze-menu-confirm = Ertele
snooze-menu-confirm-send-later = Planla
snooze-menu-confirm-reschedule = Yeniden planla
snooze-menu-pick-later = Daha ileri bir zaman seçin
snooze-menu-later-today = Bugün daha sonra
snooze-menu-in-three-hours = Üç saat sonra
snooze-menu-tomorrow = Yarın
snooze-menu-tomorrow-evening = Yarın akşam
snooze-menu-this-weekend = Bu hafta sonu
snooze-menu-next-week = Gelecek hafta
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Bugün, { $time }
snooze-menu-pick-date = Tarih seç
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Yalnızca kimse yanıt vermezse
snooze-menu-quick-times = Hızlı seçenekler
snooze-menu-time = Saat
snooze-menu-time-placeholder = Herhangi bir saat, örneğin 16:45
snooze-menu-not-a-time = Geçerli bir saat değil
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = P
snooze-menu-tuesday = S
snooze-menu-wednesday = Ç
snooze-menu-thursday = P
snooze-menu-friday = C
snooze-menu-saturday = C
snooze-menu-sunday = P
