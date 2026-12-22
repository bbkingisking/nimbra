## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Działania
queue-cancel = Anuluj
queue-cancel-all = Anuluj wszystko
queue-retry = Spróbuj ponownie
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } z { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Zacznie się po „{ $name }”
queue-waiting-online = Czeka na połączenie
queue-empty = Nic nie czeka na wysłanie.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } z { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = Działania: { $n } · { $done } z { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = Nie przeniesiono: { $n }
queue-failed-change = Nie zmieniono: { $n }
# Action names; { $name } is a label or folder.
queue-move-to = Przenieś do „{ $name }”
queue-label = Oznacz etykietą „{ $name }”
queue-unlabel = Usuń „{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = Oznaczono jako przeczytane: { $n }
queue-done-unread = Oznaczono jako nieprzeczytane: { $n }
queue-done-starred = Oznaczono gwiazdką: { $n }
queue-done-unstarred = Usunięto gwiazdkę: { $n }
queue-done-moved = Przeniesiono do „{ $name }”: { $n }
queue-back = Wróć do działań
queue-thread-cancel = Anuluj ten wątek
queue-put-back = Przywrócono
queue-sum-moved = Przeniesiono: { $n }
queue-sum-done = Gotowe: { $n }
queue-sum-waiting = Czeka: { $n }
queue-sum-cancelled = Anulowano: { $n }
queue-footer-cancel = Anuluj zatrzymuje to, co zostało.
queue-footer-undo = Cofnij odwraca wszystkie ({ $n }).
queue-ago-now = przed chwilą
queue-ago-minutes = { $n } min temu

queue-item-waiting-a11y = Czeka
queue-item-sending-a11y = W toku
queue-item-done-a11y = Gotowe
queue-item-failed-a11y = Niepowodzenie
