## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = 작업
queue-cancel = 취소
queue-cancel-all = 모두 취소
queue-retry = 다시 시도
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } / { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = “{ $name }” 후에 시작
queue-waiting-online = 연결을 기다리는 중
queue-empty = 보내기를 기다리는 항목이 없습니다.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } / { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = 작업 { $n }개 · { $done } / { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move = { $n }개를 옮기지 못했습니다
queue-failed-change = { $n }개를 변경하지 못했습니다
# Action names; { $name } is a label or folder.
queue-move-to = “{ $name }”(으)로 이동
queue-label = “{ $name }” 라벨 붙이기
queue-unlabel = “{ $name }” 떼기
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n }개 읽음으로 표시됨
queue-done-unread = { $n }개 읽지 않음으로 표시됨
queue-done-starred = { $n }개 별표 표시됨
queue-done-unstarred = { $n }개 별표 해제됨
queue-done-moved = { $n }개를 “{ $name }”(으)로 이동함
queue-back = 작업으로 돌아가기
queue-thread-cancel = 이 대화 취소
queue-put-back = 되돌림
queue-sum-moved = { $n }개 이동됨
queue-sum-done = { $n }개 완료
queue-sum-waiting = { $n }개 대기 중
queue-sum-cancelled = { $n }개 취소됨
queue-footer-cancel = 취소하면 남은 것을 멈춥니다.
queue-footer-undo = 실행 취소하면 { $n }개 모두 되돌립니다.
queue-ago-now = 방금
queue-ago-minutes = { $n }분 전

queue-item-waiting-a11y = 대기 중
queue-item-sending-a11y = 진행 중
queue-item-done-a11y = 완료
queue-item-failed-a11y = 실패
