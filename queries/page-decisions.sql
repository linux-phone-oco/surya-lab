-- The page of the decisions, the newest first, each by its brief. The page is the md column (`ikb compose`).
SELECT
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# Decisions'
  || chr(10)
  || chr(10)
  || '| date | decision | about |'
  || chr(10)
  || '|---|---|---|'
  || chr(10)
  || coalesce(
    string_agg(
      '| '
      || CAST(date AS VARCHAR)
      || ' | `'
      || id
      || '` '
      || replace(brief, '|', '\|')
      || ' | '
      || coalesce(about, '')
      || ' |',
      chr(10)
      ORDER BY
        date DESC,
        id
    ),
    ''
  )
  || chr(10) AS md
FROM
  decisions;
