-- Frees an item of what held it: its waits, the kind of that wait and its witness are emptied together, and the reason
-- is kept at the end of its note ("Freed: ..."). The rest of the item is kept. An item waits on what is outside this base
-- only while it says so; when that is settled (the author answered, the hardware came, the step is no longer needed),
-- this is the record, never a note that the wait stands in for nothing.
-- --id   string  the item
-- --why  string  why it is free: what settled the wait
SELECT
  CASE
    WHEN NOT EXISTS (
      SELECT
        1
      FROM
        backlog
      WHERE
        id = $id
    ) THEN error(
      'no backlog item '
      || $id
      || ' (tad q next lists them)'
    )
  END;

SELECT
  CASE
    WHEN (
      SELECT
        count(*)
      FROM
        backlog
      WHERE
        id = $id
    ) > 1 THEN error(
      'the id '
      || $id
      || ' names items of several places; change it with ikb set and both --key values'
    )
  END;

UPDATE backlog
SET
  waits = NULL,
  waits_kind = NULL,
  witness = NULL,
  note = concat_ws(
    ' ', note, 'Freed: '
    || $why
  )
WHERE
  id = $id;
