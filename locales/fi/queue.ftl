## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Toiminnot
queue-cancel = Peruuta
queue-cancel-all = Peruuta kaikki
queue-retry = Yritä uudelleen
# How far an action is: threads with an answer, of all of them.
queue-count = { $done }/{ $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Alkaa toiminnon ”{ $name }” jälkeen
queue-waiting-online = Odottaa yhteyttä
queue-empty = Mikään ei odota lähtöä.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done }/{ $total }
# The pill while several run; { $n } is how many.
queue-pill-several = Toimintoja: { $n } · { $done }/{ $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = Ei voitu siirtää: { $n }
queue-failed-change = Ei voitu muuttaa: { $n }
# Action names; { $name } is a label or folder.
queue-move-to = Siirrä kohteeseen ”{ $name }”
queue-label = Lisää tunniste ”{ $name }”
queue-unlabel = Poista ”{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = Merkitty luetuiksi: { $n }
queue-done-unread = Merkitty lukemattomiksi: { $n }
queue-done-starred = Tähditetty: { $n }
queue-done-unstarred = Tähti poistettu: { $n }
queue-done-moved = Siirretty kohteeseen ”{ $name }”: { $n }
queue-back = Takaisin toimintoihin
queue-thread-cancel = Peru tämä keskustelu
queue-put-back = Palautettu
queue-sum-moved = { $n } siirretty
queue-sum-done = { $n } valmis
queue-sum-waiting = { $n } odottaa
queue-sum-cancelled = { $n } peruttu
queue-footer-cancel = Peru pysäyttää sen, mitä on jäljellä.
queue-footer-undo = Kumoa peruu kaikki { $n }.
queue-ago-now = juuri nyt
queue-ago-minutes = { $n } min sitten

queue-item-waiting-a11y = Odottaa
queue-item-sending-a11y = Käynnissä
queue-item-done-a11y = Valmis
queue-item-failed-a11y = Epäonnistui
