## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Acciones
queue-cancel = Cancelar
queue-cancel-all = Cancelar todo
queue-retry = Reintentar
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } de { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Empieza después de «{ $name }»
queue-waiting-online = Esperando conexión
queue-empty = No hay nada pendiente de enviar.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } de { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } acciones · { $done } de { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } no se pudo mover
       *[other] { $n } no se pudieron mover
    }
queue-failed-change =
    { $n ->
        [one] { $n } no se pudo cambiar
       *[other] { $n } no se pudieron cambiar
    }
# Action names; { $name } is a label or folder.
queue-move-to = Mover a «{ $name }»
queue-label = Etiquetar como «{ $name }»
queue-unlabel = Quitar «{ $name }»
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } marcadas como leídas
queue-done-unread = { $n } marcadas como no leídas
queue-done-starred = { $n } destacadas
queue-done-unstarred = { $n } sin destacar
queue-done-moved = { $n } movidas a «{ $name }»
queue-back = Volver a Acciones
queue-thread-cancel = Cancelar esta conversación
queue-put-back = Devuelto
queue-sum-moved = { $n } movidas
queue-sum-done = { $n } hechas
queue-sum-waiting = { $n } en espera
queue-sum-cancelled = { $n } canceladas
queue-footer-cancel = Cancelar detiene lo que queda.
queue-footer-undo = Deshacer revierte las { $n }.
queue-ago-now = ahora mismo
queue-ago-minutes = hace { $n } min

queue-item-waiting-a11y = En espera
queue-item-sending-a11y = En curso
queue-item-done-a11y = Hecho
queue-item-failed-a11y = Falló
