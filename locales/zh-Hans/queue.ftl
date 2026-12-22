## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = 操作
queue-cancel = 取消
queue-cancel-all = 全部取消
queue-retry = 重试
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } / { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = 在“{ $name }”之后开始
queue-waiting-online = 等待联网
queue-empty = 没有等待发出的内容。
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } / { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } 个操作 · { $done } / { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = { $n } 个无法移动
queue-failed-change = { $n } 个无法更改
# Action names; { $name } is a label or folder.
queue-move-to = 移到“{ $name }”
queue-label = 添加标签“{ $name }”
queue-unlabel = 移除“{ $name }”
# A finished action, under its name; { $n } is how many threads.
queue-done-read = 已将 { $n } 个标记为已读
queue-done-unread = 已将 { $n } 个标记为未读
queue-done-starred = 已为 { $n } 个加星标
queue-done-unstarred = 已取消 { $n } 个星标
queue-done-moved = 已将 { $n } 个移到“{ $name }”
queue-back = 返回操作
queue-thread-cancel = 取消此对话
queue-put-back = 已放回
queue-sum-moved = 已移动 { $n } 封
queue-sum-done = 已完成 { $n } 封
queue-sum-waiting = 等待中 { $n } 封
queue-sum-cancelled = 已取消 { $n } 封
queue-footer-cancel = “取消”会停止剩余部分。
queue-footer-undo = “撤销”会还原全部 { $n } 封。
queue-ago-now = 刚刚
queue-ago-minutes = { $n } 分钟前

queue-item-waiting-a11y = 等待中
queue-item-sending-a11y = 进行中
queue-item-done-a11y = 已完成
queue-item-failed-a11y = 失败
