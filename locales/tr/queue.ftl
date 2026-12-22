## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = İşlemler
queue-cancel = Vazgeç
queue-cancel-all = Tümünden vazgeç
queue-retry = Yeniden dene
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } / { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = “{ $name }” bittikten sonra başlar
queue-waiting-online = Bağlantı bekleniyor
queue-empty = Gönderilmeyi bekleyen bir şey yok.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } / { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } işlem · { $done } / { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = { $n } taşınamadı
queue-failed-change = { $n } değiştirilemedi
# Action names; { $name } is a label or folder.
queue-move-to = “{ $name }” klasörüne taşı
queue-label = “{ $name }” etiketini uygula
queue-unlabel = “{ $name }” etiketini kaldır
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } okundu olarak işaretlendi
queue-done-unread = { $n } okunmadı olarak işaretlendi
queue-done-starred = { $n } yıldızlandı
queue-done-unstarred = { $n } yıldızı kaldırıldı
queue-done-moved = { $n } “{ $name }” klasörüne taşındı
queue-back = İşlemlere dön
queue-thread-cancel = Bu görüşmeden vazgeç
queue-put-back = Geri kondu
queue-sum-moved = { $n } taşındı
queue-sum-done = { $n } tamamlandı
queue-sum-waiting = { $n } bekliyor
queue-sum-cancelled = { $n } iptal edildi
queue-footer-cancel = Vazgeç, kalanları durdurur.
queue-footer-undo = Geri al, { $n } değişikliğin tümünü geri alır.
queue-ago-now = az önce
queue-ago-minutes = { $n } dk önce

queue-item-waiting-a11y = Bekliyor
queue-item-sending-a11y = Sürüyor
queue-item-done-a11y = Tamam
queue-item-failed-a11y = Başarısız
