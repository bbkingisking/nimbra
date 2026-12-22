## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Handlinger
queue-cancel = Avbryt
queue-cancel-all = Avbryt alle
queue-retry = Prøv igjen
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } av { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Starter etter «{ $name }»
queue-waiting-online = Venter på tilkobling
queue-empty = Ingenting venter på å bli sendt.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } av { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } handlinger · { $done } av { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } kunne ikke flyttes
       *[other] { $n } kunne ikke flyttes
    }
queue-failed-change =
    { $n ->
        [one] { $n } kunne ikke endres
       *[other] { $n } kunne ikke endres
    }
# Action names; { $name } is a label or folder.
queue-move-to = Flytt til «{ $name }»
queue-label = Merk med «{ $name }»
queue-unlabel = Fjern «{ $name }»
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } markert som lest
queue-done-unread = { $n } markert som ulest
queue-done-starred = { $n } med stjerne
queue-done-unstarred = { $n } uten stjerne
queue-done-moved = { $n } flyttet til «{ $name }»
queue-back = Tilbake til Handlinger
queue-thread-cancel = Avbryt denne samtalen
queue-put-back = Lagt tilbake
queue-sum-moved = { $n } flyttet
queue-sum-done = { $n } ferdige
queue-sum-waiting = { $n } venter
queue-sum-cancelled = { $n } avbrutt
queue-footer-cancel = Avbryt stopper det som er igjen.
queue-footer-undo = Angre tilbakestiller alle { $n }.
queue-ago-now = akkurat nå
queue-ago-minutes = for { $n } min siden

queue-item-waiting-a11y = Venter
queue-item-sending-a11y = Pågår
queue-item-done-a11y = Ferdig
queue-item-failed-a11y = Mislyktes
