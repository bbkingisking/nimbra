## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Aktionen
queue-cancel = Abbrechen
queue-cancel-all = Alle abbrechen
queue-retry = Erneut versuchen
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } von { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Startet nach „{ $name }“
queue-waiting-online = Wartet auf die Verbindung
queue-empty = Nichts wartet darauf, gesendet zu werden.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } von { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } Aktionen · { $done } von { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } konnte nicht verschoben werden
       *[other] { $n } konnten nicht verschoben werden
    }
queue-failed-change =
    { $n ->
        [one] { $n } konnte nicht geändert werden
       *[other] { $n } konnten nicht geändert werden
    }
# Action names; { $name } is a label or folder.
queue-move-to = Nach „{ $name }“ verschieben
queue-label = Mit „{ $name }“ labeln
queue-unlabel = „{ $name }“ entfernen
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } als gelesen markiert
queue-done-unread = { $n } als ungelesen markiert
queue-done-starred = { $n } mit Stern markiert
queue-done-unstarred = { $n } Stern entfernt
queue-done-moved = { $n } nach „{ $name }“ verschoben
queue-back = Zurück zu Aktionen
queue-thread-cancel = Diese Konversation abbrechen
queue-put-back = Zurückgelegt
queue-sum-moved = { $n } verschoben
queue-sum-done = { $n } erledigt
queue-sum-waiting = { $n } wartend
queue-sum-cancelled = { $n } abgebrochen
queue-footer-cancel = Abbrechen stoppt, was noch übrig ist.
queue-footer-undo = Rückgängig macht alle { $n } rückgängig.
queue-ago-now = gerade eben
queue-ago-minutes = vor { $n } Min.

queue-item-waiting-a11y = Wartend
queue-item-sending-a11y = Läuft
queue-item-done-a11y = Erledigt
queue-item-failed-a11y = Fehlgeschlagen
