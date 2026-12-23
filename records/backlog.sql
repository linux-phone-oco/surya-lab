-- An item of work ahead, or done (an item of that id is replaced).
-- --id          string        the purpose's name: two to four words in dashes, at most 24 characters - the one name its session, branch and brief carry (made from the title when not given)
-- --title       string        what it is
-- --status      string = open  open, in-progress, done, or dropped (closed without doing: the note says why, and whose word - the author's turn if he decided)
-- --note        string?       where it stands, and the next step
-- --waits       string?       what it waits on that is outside this base: the author, a SIM card, hardware (never an item: blocked-by)
-- --waits-kind  string?       with --waits: hands (only his body can do it, on hardware), money, post (a post in his name), direction (a choice only he makes), or none (not the author: a SIM card, a part)
-- --blocked-by  string?       the items of this base it waits on, ids comma-separated: it is clear once each is done
-- --hardware    string?       the hardware (ids of tad q hardware) it cannot be done without: it waits until each is owned and none refuted
-- --about       string?       what it is about: a part of the device or a backlog item (tad q about lists them)
-- --opened      date = today  when it was opened
-- --needs       string?       phone, research or build: the lane's queue of that kind (tad q ready --for picks from it)
-- --proof       string?       the test whose pass proves it done (a test id, or the test still to write)
-- --rank        integer?      where it stands in the queue, by the author's order: 1 first
-- --witness     string?       person: a step the author must see or hear - not ready for an unattended session unless a go is open (ikb backlog-go)
SELECT
  CASE
    WHEN $hardware IS NOT NULL
    AND EXISTS (
      SELECT
        1
      FROM
        unnest(string_split($hardware, ',')) AS t (x)
      WHERE
        trim(t.x) NOT IN (
          SELECT
            id
          FROM
            hardware
        )
    ) THEN error(
      'hardware names none of this base: '
      || (
        SELECT
          string_agg(trim(t.x), ', ')
        FROM
          unnest(string_split($hardware, ',')) AS t (x)
        WHERE
          trim(t.x) NOT IN (
            SELECT
              id
            FROM
              hardware
          )
      )
      || ' (ikb hardware records one)'
    )
  END;

SELECT
  CASE
    WHEN $blocked_by IS NOT NULL
    AND EXISTS (
      SELECT
        1
      FROM
        unnest(string_split($blocked_by, ',')) AS t (x)
      WHERE
        trim(t.x) NOT IN (
          SELECT
            id
          FROM
            backlog
        )
    ) THEN error(
      'blocked-by names no item of this base: '
      || (
        SELECT
          string_agg(trim(t.x), ', ')
        FROM
          unnest(string_split($blocked_by, ',')) AS t (x)
        WHERE
          trim(t.x) NOT IN (
            SELECT
              id
            FROM
              backlog
          )
      )
      || ' (tad q next lists the items)'
    )
  END;

SELECT
  CASE
    WHEN $waits IS NOT NULL
    AND $waits_kind IS NULL THEN error(
      'a wait names its kind: --waits-kind hands, money, post, direction or none (an agent does not wait on the author for what it can look into, decide or build)'
    )
    WHEN $waits IS NULL
    AND $waits_kind IS NOT NULL THEN error('--waits-kind goes with --waits')
  END;

SELECT
  CASE
    WHEN $status = 'dropped'
    AND $note IS NULL THEN error(
      'a dropped item needs its note: why it was dropped, and whose word'
    )
  END;

DELETE FROM backlog
WHERE
  id = $id;

INSERT INTO
  backlog (
    id,
    title,
    status,
    note,
    waits,
    waits_kind,
    blocked_by,
    hardware,
    about,
    opened,
    needs,
    proof,
    rank,
    witness
  )
VALUES
  (
    $id,
    $title,
    $status,
    $note,
    $waits,
    $waits_kind,
    $blocked_by,
    $hardware,
    $about,
    $opened,
    $needs,
    $proof,
    $rank,
    $witness
  );
