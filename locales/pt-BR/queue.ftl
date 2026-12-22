## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Ações
queue-cancel = Cancelar
queue-cancel-all = Cancelar tudo
queue-retry = Tentar de novo
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } de { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Começa depois de “{ $name }”
queue-waiting-online = Aguardando conexão
queue-empty = Nada esperando para ser enviado.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } de { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } ações · { $done } de { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } não pôde ser movida
       *[other] { $n } não puderam ser movidas
    }
queue-failed-change =
    { $n ->
        [one] { $n } não pôde ser alterada
       *[other] { $n } não puderam ser alteradas
    }
# Action names; { $name } is a label or folder.
queue-move-to = Mover para “{ $name }”
queue-label = Marcar com “{ $name }”
queue-unlabel = Remover “{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } marcadas como lidas
queue-done-unread = { $n } marcadas como não lidas
queue-done-starred = { $n } com estrela
queue-done-unstarred = { $n } sem estrela
queue-done-moved = { $n } movidas para “{ $name }”
queue-back = Voltar para Ações
queue-thread-cancel = Cancelar esta conversa
queue-put-back = Devolvida
queue-sum-moved = { $n } movidas
queue-sum-done = { $n } concluídas
queue-sum-waiting = { $n } aguardando
queue-sum-cancelled = { $n } canceladas
queue-footer-cancel = Cancelar interrompe o que falta.
queue-footer-undo = Desfazer reverte todas as { $n }.
queue-ago-now = agora mesmo
queue-ago-minutes = há { $n } min

queue-item-waiting-a11y = Aguardando
queue-item-sending-a11y = Em andamento
queue-item-done-a11y = Concluída
queue-item-failed-a11y = Falhou
