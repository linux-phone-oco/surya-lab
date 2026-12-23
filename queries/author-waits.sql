-- Every open item that waits on the author - or on something with no kind named yet - with the kind of the wait
-- (hands, money, post, direction; `missing` is a wait whose kind is not named: put it right with ikb set, or lift the wait),
-- how many days since the item was opened, and the words of the wait. The longest-waiting first; for the daily drift round.
SELECT
  id,
  coalesce(waits_kind, 'missing') AS kind,
  (current_date - opened) AS age_days,
  waits AS text
FROM
  backlog
WHERE
  status IN ('open', 'in-progress')
  AND waits IS NOT NULL
  AND coalesce(waits_kind, 'missing') <> 'none'
ORDER BY
  age_days DESC,
  id
