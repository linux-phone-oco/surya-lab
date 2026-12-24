-- The page of the open work by rank: in progress first, then open, the lowest rank first. The page is the md column (`ikb compose`).
SELECT
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# The work ahead'
  || chr(10)
  || chr(10)
  || '| item | status | about | what |'
  || chr(10)
  || '|---|---|---|---|'
  || chr(10)
  || coalesce(
    string_agg(
      '| `'
      || id
      || '` | '
      || status
      || ' | '
      || coalesce(about, '')
      || ' | '
      || replace(title, '|', '\|')
      || ' |',
      chr(10)
      ORDER BY
        CASE status
          WHEN 'in-progress' THEN 0
          ELSE 1
        END,
        coalesce(rank, 1000000),
        id
    ),
    ''
  )
  || chr(10) AS md
FROM
  backlog
WHERE
  status IN ('open', 'in-progress');
