## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Ενέργειες
queue-cancel = Ακύρωση
queue-cancel-all = Ακύρωση όλων
queue-retry = Δοκιμάστε ξανά
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } από { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Ξεκινά μετά το «{ $name }»
queue-waiting-online = Αναμονή για σύνδεση
queue-empty = Τίποτα δεν περιμένει να σταλεί.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } από { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = Ενέργειες: { $n } · { $done } από { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = Δεν μετακινήθηκαν: { $n }
queue-failed-change = Δεν άλλαξαν: { $n }
# Action names; { $name } is a label or folder.
queue-move-to = Μετακίνηση στο «{ $name }»
queue-label = Ετικέτα «{ $name }»
queue-unlabel = Αφαίρεση «{ $name }»
# A finished action, under its name; { $n } is how many threads.
queue-done-read = Σημειώθηκαν ως αναγνωσμένα: { $n }
queue-done-unread = Σημειώθηκαν ως μη αναγνωσμένα: { $n }
queue-done-starred = Με αστέρι: { $n }
queue-done-unstarred = Χωρίς αστέρι: { $n }
queue-done-moved = Μετακινήθηκαν στο «{ $name }»: { $n }
queue-back = Πίσω στις Ενέργειες
queue-thread-cancel = Ακύρωση αυτής της συζήτησης
queue-put-back = Επιστράφηκε
queue-sum-moved = { $n } μετακινήθηκαν
queue-sum-done = { $n } ολοκληρώθηκαν
queue-sum-waiting = { $n } σε αναμονή
queue-sum-cancelled = { $n } ακυρώθηκαν
queue-footer-cancel = Η Ακύρωση σταματά ό,τι απομένει.
queue-footer-undo = Η Αναίρεση αντιστρέφει και τα { $n }.
queue-ago-now = μόλις τώρα
queue-ago-minutes = πριν από { $n } λεπ.

queue-item-waiting-a11y = Σε αναμονή
queue-item-sending-a11y = Σε εξέλιξη
queue-item-done-a11y = Ολοκληρώθηκε
queue-item-failed-a11y = Απέτυχε
