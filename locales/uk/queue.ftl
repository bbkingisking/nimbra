## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Дії
queue-cancel = Скасувати
queue-cancel-all = Скасувати все
queue-retry = Спробувати ще раз
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } з { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Почнеться після «{ $name }»
queue-waiting-online = Чекає на з’єднання
queue-empty = Нічого не чекає на надсилання.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } з { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = Дій: { $n } · { $done } з { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = Не переміщено: { $n }
queue-failed-change = Не змінено: { $n }
# Action names; { $name } is a label or folder.
queue-move-to = Перемістити в «{ $name }»
queue-label = Додати мітку «{ $name }»
queue-unlabel = Прибрати «{ $name }»
# A finished action, under its name; { $n } is how many threads.
queue-done-read = Позначено прочитаними: { $n }
queue-done-unread = Позначено непрочитаними: { $n }
queue-done-starred = Позначено зірочкою: { $n }
queue-done-unstarred = Знято зірочку: { $n }
queue-done-moved = Переміщено в «{ $name }»: { $n }
queue-back = Назад до дій
queue-thread-cancel = Скасувати цю розмову
queue-put-back = Повернуто
queue-sum-moved = Переміщено: { $n }
queue-sum-done = Готово: { $n }
queue-sum-waiting = Чекає: { $n }
queue-sum-cancelled = Скасовано: { $n }
queue-footer-cancel = «Скасувати» зупинить те, що лишилося.
queue-footer-undo = «Повернути» скасує всі ({ $n }).
queue-ago-now = щойно
queue-ago-minutes = { $n } хв тому

queue-item-waiting-a11y = Чекає
queue-item-sending-a11y = Виконується
queue-item-done-a11y = Готово
queue-item-failed-a11y = Помилка
