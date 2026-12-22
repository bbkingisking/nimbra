## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Azioni
queue-cancel = Annulla
queue-cancel-all = Annulla tutto
queue-retry = Riprova
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } di { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Parte dopo «{ $name }»
queue-waiting-online = In attesa della connessione
queue-empty = Niente in attesa di essere inviato.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } di { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } azioni · { $done } di { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } non spostata
       *[other] { $n } non spostate
    }
queue-failed-change =
    { $n ->
        [one] { $n } non modificata
       *[other] { $n } non modificate
    }
# Action names; { $name } is a label or folder.
queue-move-to = Sposta in «{ $name }»
queue-label = Applica l’etichetta «{ $name }»
queue-unlabel = Rimuovi «{ $name }»
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } segnate come lette
queue-done-unread = { $n } segnate come non lette
queue-done-starred = { $n } con stella
queue-done-unstarred = { $n } senza stella
queue-done-moved = { $n } spostate in «{ $name }»
queue-back = Torna alle azioni
queue-thread-cancel = Annulla questa conversazione
queue-put-back = Rimessa a posto
queue-sum-moved = { $n } spostate
queue-sum-done = { $n } fatte
queue-sum-waiting = { $n } in attesa
queue-sum-cancelled = { $n } annullate
queue-footer-cancel = Annulla ferma ciò che resta.
queue-footer-undo = Annulla azione ripristina tutte le { $n }.
queue-ago-now = adesso
queue-ago-minutes = { $n } min fa

queue-item-waiting-a11y = In attesa
queue-item-sending-a11y = In corso
queue-item-done-a11y = Fatto
queue-item-failed-a11y = Non riuscito
