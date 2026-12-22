## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Acties
queue-cancel = Annuleer
queue-cancel-all = Annuleer alles
queue-retry = Probeer opnieuw
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } van { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Begint na “{ $name }”
queue-waiting-online = Wacht op verbinding
queue-empty = Er wacht niets om verstuurd te worden.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } van { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } acties · { $done } van { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } kon niet worden verplaatst
       *[other] { $n } konden niet worden verplaatst
    }
queue-failed-change =
    { $n ->
        [one] { $n } kon niet worden gewijzigd
       *[other] { $n } konden niet worden gewijzigd
    }
# Action names; { $name } is a label or folder.
queue-move-to = Verplaats naar “{ $name }”
queue-label = Label met “{ $name }”
queue-unlabel = Verwijder “{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } gemarkeerd als gelezen
queue-done-unread = { $n } gemarkeerd als ongelezen
queue-done-starred = { $n } met ster
queue-done-unstarred = { $n } zonder ster
queue-done-moved = { $n } verplaatst naar “{ $name }”
queue-back = Terug naar Acties
queue-thread-cancel = Dit gesprek annuleren
queue-put-back = Teruggezet
queue-sum-moved = { $n } verplaatst
queue-sum-done = { $n } klaar
queue-sum-waiting = { $n } wachtend
queue-sum-cancelled = { $n } geannuleerd
queue-footer-cancel = Annuleer stopt wat nog over is.
queue-footer-undo = Ongedaan maken draait alle { $n } terug.
queue-ago-now = zojuist
queue-ago-minutes = { $n } min geleden

queue-item-waiting-a11y = Wachtend
queue-item-sending-a11y = Bezig
queue-item-done-a11y = Klaar
queue-item-failed-a11y = Mislukt
