## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Veprime
queue-cancel = Anulo
queue-cancel-all = Anuloji të gjitha
queue-retry = Provo përsëri
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } nga { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Fillon pas “{ $name }”
queue-waiting-online = Pret lidhjen
queue-empty = Asgjë nuk pret të dërgohet.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } nga { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } veprime · { $done } nga { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } nuk u zhvendos
       *[other] { $n } nuk u zhvendosën
    }
queue-failed-change =
    { $n ->
        [one] { $n } nuk u ndryshua
       *[other] { $n } nuk u ndryshuan
    }
# Action names; { $name } is a label or folder.
queue-move-to = Zhvendos te “{ $name }”
queue-label = Etiketo “{ $name }”
queue-unlabel = Hiq “{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } u shënuan si të lexuara
queue-done-unread = { $n } u shënuan si të palexuara
queue-done-starred = { $n } me yll
queue-done-unstarred = { $n } pa yll
queue-done-moved = { $n } u zhvendosën te “{ $name }”
queue-back = Kthehu te Veprimet
queue-thread-cancel = Anulo këtë bisedë
queue-put-back = U kthye
queue-sum-moved = { $n } u zhvendosën
queue-sum-done = { $n } u kryen
queue-sum-waiting = { $n } në pritje
queue-sum-cancelled = { $n } u anuluan
queue-footer-cancel = Anulo ndalon atë që ka mbetur.
queue-footer-undo = Zhbëj i kthen të { $n }.
queue-ago-now = tani
queue-ago-minutes = para { $n } min

queue-item-waiting-a11y = Në pritje
queue-item-sending-a11y = Në vazhdim
queue-item-done-a11y = Kryer
queue-item-failed-a11y = Dështoi
