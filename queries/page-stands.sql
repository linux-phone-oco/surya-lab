-- The page of how each subject stands now: its latest summary. The page is the md column (`ikb compose`).
WITH
  latest AS (
    SELECT
      *
    FROM
      summaries
    QUALIFY
      row_number() OVER (
        PARTITION BY
          about
        ORDER BY
          date DESC
      ) = 1
  )
SELECT
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# How it stands'
  || chr(10)
  || chr(10)
  || coalesce(
    string_agg(
      '## '
      || about
      || ' ('
      || CAST(date AS VARCHAR)
      || ')'
      || chr(10)
      || chr(10)
      || says,
      chr(10)
      || chr(10)
      ORDER BY
        about
    ),
    ''
  )
  || chr(10) AS md
FROM
  latest;
