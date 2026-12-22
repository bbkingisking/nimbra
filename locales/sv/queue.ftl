## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Åtgärder
queue-cancel = Avbryt
queue-cancel-all = Avbryt alla
queue-retry = Försök igen
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } av { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Börjar efter ”{ $name }”
queue-waiting-online = Väntar på anslutning
queue-empty = Inget väntar på att skickas.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } av { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } åtgärder · { $done } av { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } kunde inte flyttas
       *[other] { $n } kunde inte flyttas
    }
queue-failed-change =
    { $n ->
        [one] { $n } kunde inte ändras
       *[other] { $n } kunde inte ändras
    }
# Action names; { $name } is a label or folder.
queue-move-to = Flytta till ”{ $name }”
queue-label = Etikettera ”{ $name }”
queue-unlabel = Ta bort ”{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } markerade som lästa
queue-done-unread = { $n } markerade som olästa
queue-done-starred = { $n } stjärnmärkta
queue-done-unstarred = { $n } utan stjärna
queue-done-moved = { $n } flyttade till ”{ $name }”
queue-back = Tillbaka till Åtgärder
queue-thread-cancel = Avbryt den här konversationen
queue-put-back = Återlagd
queue-sum-moved = { $n } flyttade
queue-sum-done = { $n } klara
queue-sum-waiting = { $n } väntar
queue-sum-cancelled = { $n } avbrutna
queue-footer-cancel = Avbryt stoppar det som är kvar.
queue-footer-undo = Ångra återställer alla { $n }.
queue-ago-now = nyss
queue-ago-minutes = för { $n } min sedan

queue-item-waiting-a11y = Väntar
queue-item-sending-a11y = Pågår
queue-item-done-a11y = Klart
queue-item-failed-a11y = Misslyckades
