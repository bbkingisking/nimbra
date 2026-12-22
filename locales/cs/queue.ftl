## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Akce
queue-cancel = Zrušit
queue-cancel-all = Zrušit vše
queue-retry = Zkusit znovu
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } z { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Začne po „{ $name }“
queue-waiting-online = Čeká na připojení
queue-empty = Nic nečeká na odeslání.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } z { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = Akce: { $n } · { $done } z { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = Nepřesunuto: { $n }
queue-failed-change = Nezměněno: { $n }
# Action names; { $name } is a label or folder.
queue-move-to = Přesunout do „{ $name }“
queue-label = Označit štítkem „{ $name }“
queue-unlabel = Odebrat „{ $name }“
# A finished action, under its name; { $n } is how many threads.
queue-done-read = Označeno jako přečtené: { $n }
queue-done-unread = Označeno jako nepřečtené: { $n }
queue-done-starred = Označeno hvězdičkou: { $n }
queue-done-unstarred = Odebrána hvězdička: { $n }
queue-done-moved = Přesunuto do „{ $name }“: { $n }
queue-back = Zpět na akce
queue-thread-cancel = Zrušit tuto konverzaci
queue-put-back = Vráceno
queue-sum-moved = Přesunuto: { $n }
queue-sum-done = Hotovo: { $n }
queue-sum-waiting = Čeká: { $n }
queue-sum-cancelled = Zrušeno: { $n }
queue-footer-cancel = Zrušit zastaví, co zbývá.
queue-footer-undo = Zpět vrátí všechny ({ $n }).
queue-ago-now = právě teď
queue-ago-minutes = před { $n } min

queue-item-waiting-a11y = Čeká
queue-item-sending-a11y = Probíhá
queue-item-done-a11y = Hotovo
queue-item-failed-a11y = Selhalo
