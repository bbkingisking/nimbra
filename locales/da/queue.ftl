## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Handlinger
queue-cancel = Annuller
queue-cancel-all = Annuller alle
queue-retry = Prøv igen
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } af { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Starter efter “{ $name }”
queue-waiting-online = Venter på forbindelse
queue-empty = Intet venter på at blive sendt.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } af { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } handlinger · { $done } af { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } kunne ikke flyttes
       *[other] { $n } kunne ikke flyttes
    }
queue-failed-change =
    { $n ->
        [one] { $n } kunne ikke ændres
       *[other] { $n } kunne ikke ændres
    }
# Action names; { $name } is a label or folder.
queue-move-to = Flyt til “{ $name }”
queue-label = Tilføj etiketten “{ $name }”
queue-unlabel = Fjern “{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } markeret som læst
queue-done-unread = { $n } markeret som ulæst
queue-done-starred = { $n } med stjerne
queue-done-unstarred = { $n } uden stjerne
queue-done-moved = { $n } flyttet til “{ $name }”
queue-back = Tilbage til Handlinger
queue-thread-cancel = Annuller denne samtale
queue-put-back = Lagt tilbage
queue-sum-moved = { $n } flyttet
queue-sum-done = { $n } færdige
queue-sum-waiting = { $n } venter
queue-sum-cancelled = { $n } annulleret
queue-footer-cancel = Annuller stopper det, der er tilbage.
queue-footer-undo = Fortryd tilbagefører alle { $n }.
queue-ago-now = lige nu
queue-ago-minutes = for { $n } min. siden

queue-item-waiting-a11y = Venter
queue-item-sending-a11y = I gang
queue-item-done-a11y = Færdig
queue-item-failed-a11y = Mislykkedes
