# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = 1時間後
scheduling-this-evening = 今晩
scheduling-tomorrow-morning = 明日の朝
scheduling-monday-morning = 月曜日の朝

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = { $when }に送信予定です。送信するにはNimbraを開いたままにしてください。
scheduling-sample-mode = サンプルモード：何も予約されません。
scheduling-sample-mode-send = サンプルモード：何も送信されません。
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = 「{ $subject }」は予約されませんでした。下書きにあります。
scheduling-sent = 送信予定のメッセージを送信しました：{ $subject }
scheduling-sent-now = 送信しました：{ $subject }
scheduling-gone = 「{ $subject }」は下書きにもうありません。送信されたかどうか送信済みを確認してください。
scheduling-not-sent = 「{ $subject }」は送信されませんでした。予約はそのまま残り、予定の時刻にもう一度送信を試みます。
scheduling-maybe-sent =
    { $n ->
       *[other] 送信予定のメッセージ{ $n }件がすでに送信された可能性があります。もう一度送信する前に送信済みを確認してください。下書きにあります。
    }
scheduling-not-saved = 送信予約を保存できませんでした。
scheduling-not-cancelled = 送信予約をキャンセルできませんでした。
scheduling-cancelled = 送信予約をキャンセルしました。下書きにあります。
scheduling-being-sent = 現在送信中です。
scheduling-no-longer = もう送信予約されていません。
scheduling-not-connected = このアカウントは現在接続されていません。
# { $when } is a full date and time.
scheduling-rescheduled = { $when }に予約を変更しました。
scheduling-opened-draft = このメッセージは{ $when }に送信予定です。編集しても時刻は変わりません。「送信」を押すと今すぐ送信します。

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = { $when }に送信
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = 宛先：{ $names }
scheduling-to-nobody = 宛先：（受信者なし）
# Its recipients are not read yet.
scheduling-to-unknown = 宛先：…
scheduling-send-now = 今すぐ送信
scheduling-sending = 送信中…
scheduling-send-it-now = 今すぐ送信
scheduling-change-time = 時刻を変更
scheduling-change-time-tip = 送信時刻を変更
scheduling-cancel = 送信予約をキャンセル
scheduling-cancel-tip = 送信予約をキャンセル：下書きに残ります

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = スヌーズ
snooze-menu-title-send-later = あとで送信
snooze-menu-title-reschedule = 時刻を変更
# The button under the calendar.
snooze-menu-confirm = スヌーズ
snooze-menu-confirm-send-later = 予約
snooze-menu-confirm-reschedule = 予約を変更
snooze-menu-pick-later = もっと後の時刻を選んでください
snooze-menu-later-today = 今日の後ほど
snooze-menu-in-three-hours = 3時間後
snooze-menu-tomorrow = 明日
snooze-menu-tomorrow-evening = 明日の晩
snooze-menu-this-weekend = 今週末
snooze-menu-next-week = 来週
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = 今日 { $time }
snooze-menu-pick-date = 日付を選択
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = 返信がない場合のみ
snooze-menu-quick-times = クイック選択
snooze-menu-time = 時刻
snooze-menu-time-placeholder = 16:45などの任意の時刻
snooze-menu-not-a-time = 時刻ではありません
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = 月
snooze-menu-tuesday = 火
snooze-menu-wednesday = 水
snooze-menu-thursday = 木
snooze-menu-friday = 金
snooze-menu-saturday = 土
snooze-menu-sunday = 日
