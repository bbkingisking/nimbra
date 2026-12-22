## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = アクション
queue-cancel = キャンセル
queue-cancel-all = すべてキャンセル
queue-retry = もう一度試す
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } / { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = 「{ $name }」の後に開始
queue-waiting-online = 接続を待っています
queue-empty = 送信を待っているものはありません。
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } / { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n }件のアクション · { $done } / { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = { $n }件を移動できませんでした
queue-failed-change = { $n }件を変更できませんでした
# Action names; { $name } is a label or folder.
queue-move-to = 「{ $name }」に移動
queue-label = 「{ $name }」ラベルを付ける
queue-unlabel = 「{ $name }」を外す
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n }件を既読にしました
queue-done-unread = { $n }件を未読にしました
queue-done-starred = { $n }件にスターを付けました
queue-done-unstarred = { $n }件のスターを外しました
queue-done-moved = { $n }件を「{ $name }」に移動しました
queue-back = アクションに戻る
queue-thread-cancel = この会話をキャンセル
queue-put-back = 元に戻しました
queue-sum-moved = { $n }件移動済み
queue-sum-done = { $n }件完了
queue-sum-waiting = { $n }件待機中
queue-sum-cancelled = { $n }件キャンセル
queue-footer-cancel = キャンセルすると残りを止めます。
queue-footer-undo = 取り消すと{ $n }件すべてを元に戻します。
queue-ago-now = たった今
queue-ago-minutes = { $n }分前

queue-item-waiting-a11y = 待機中
queue-item-sending-a11y = 処理中
queue-item-done-a11y = 完了
queue-item-failed-a11y = 失敗
