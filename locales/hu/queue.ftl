## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Műveletek
queue-cancel = Mégsem
queue-cancel-all = Mind leállítása
queue-retry = Újra
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } / { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = „{ $name }” után indul
queue-waiting-online = Kapcsolatra vár
queue-empty = Semmi sem vár küldésre.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } / { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } művelet · { $done } / { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = { $n } nem helyezhető át
queue-failed-change = { $n } nem módosítható
# Action names; { $name } is a label or folder.
queue-move-to = Áthelyezés ide: „{ $name }”
queue-label = Címkézés: „{ $name }”
queue-unlabel = „{ $name }” eltávolítása
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } olvasottnak jelölve
queue-done-unread = { $n } olvasatlannak jelölve
queue-done-starred = { $n } csillagozva
queue-done-unstarred = { $n } csillag nélkül
queue-done-moved = { $n } áthelyezve ide: „{ $name }”
queue-back = Vissza a műveletekhez
queue-thread-cancel = Beszélgetés megszakítása
queue-put-back = Visszatéve
queue-sum-moved = { $n } áthelyezve
queue-sum-done = { $n } kész
queue-sum-waiting = { $n } vár
queue-sum-cancelled = { $n } megszakítva
queue-footer-cancel = A Mégse leállítja, ami még hátravan.
queue-footer-undo = A Visszavonás mind a(z) { $n } változást visszaállítja.
queue-ago-now = az imént
queue-ago-minutes = { $n } perce

queue-item-waiting-a11y = Várakozik
queue-item-sending-a11y = Folyamatban
queue-item-done-a11y = Kész
queue-item-failed-a11y = Sikertelen
