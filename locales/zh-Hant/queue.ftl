## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = 動作
queue-cancel = 取消
queue-cancel-all = 全部取消
queue-retry = 再試一次
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } / { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = 在「{ $name }」之後開始
queue-waiting-online = 等待連線
queue-empty = 沒有等待送出的項目。
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } / { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } 個動作 · { $done } / { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = { $n } 個無法移動
queue-failed-change = { $n } 個無法變更
# Action names; { $name } is a label or folder.
queue-move-to = 移到「{ $name }」
queue-label = 加上標籤「{ $name }」
queue-unlabel = 移除「{ $name }」
# A finished action, under its name; { $n } is how many threads.
queue-done-read = 已將 { $n } 個標示為已讀
queue-done-unread = 已將 { $n } 個標示為未讀
queue-done-starred = 已為 { $n } 個加上星號
queue-done-unstarred = 已移除 { $n } 個星號
queue-done-moved = 已將 { $n } 個移到「{ $name }」
queue-back = 返回動作
queue-thread-cancel = 取消此對話
queue-put-back = 已放回
queue-sum-moved = 已移動 { $n } 封
queue-sum-done = 已完成 { $n } 封
queue-sum-waiting = 等待中 { $n } 封
queue-sum-cancelled = 已取消 { $n } 封
queue-footer-cancel = 「取消」會停止剩下的部分。
queue-footer-undo = 「復原」會還原全部 { $n } 封。
queue-ago-now = 剛剛
queue-ago-minutes = { $n } 分鐘前

queue-item-waiting-a11y = 等待中
queue-item-sending-a11y = 進行中
queue-item-done-a11y = 已完成
queue-item-failed-a11y = 失敗
