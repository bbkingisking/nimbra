## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Действия
queue-cancel = Отменить
queue-cancel-all = Отменить все
queue-retry = Повторить
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } из { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Начнётся после «{ $name }»
queue-waiting-online = Ждёт подключения
queue-empty = Ничего не ждёт отправки.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } из { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = Действий: { $n } · { $done } из { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = Не перемещено: { $n }
queue-failed-change = Не изменено: { $n }
# Action names; { $name } is a label or folder.
queue-move-to = Переместить в «{ $name }»
queue-label = Добавить ярлык «{ $name }»
queue-unlabel = Убрать «{ $name }»
# A finished action, under its name; { $n } is how many threads.
queue-done-read = Отмечено прочитанным: { $n }
queue-done-unread = Отмечено непрочитанным: { $n }
queue-done-starred = Помечено звёздочкой: { $n }
queue-done-unstarred = Снята звёздочка: { $n }
queue-done-moved = Перемещено в «{ $name }»: { $n }
queue-back = Назад к действиям
queue-thread-cancel = Отменить эту цепочку
queue-put-back = Возвращено
queue-sum-moved = Перемещено: { $n }
queue-sum-done = Готово: { $n }
queue-sum-waiting = Ждёт: { $n }
queue-sum-cancelled = Отменено: { $n }
queue-footer-cancel = «Отменить» остановит то, что осталось.
queue-footer-undo = «Вернуть» отменит все ({ $n }).
queue-ago-now = только что
queue-ago-minutes = { $n } мин назад

queue-item-waiting-a11y = Ждёт
queue-item-sending-a11y = Выполняется
queue-item-done-a11y = Готово
queue-item-failed-a11y = Ошибка
