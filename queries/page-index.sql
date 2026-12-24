-- The page that lists the composed pages of a base (docs/composed/README.md), each with what it holds. The page is the md column (`ikb compose`).
SELECT
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# Composed pages'
  || chr(10)
  || chr(10)
  || 'Written whole by `ikb compose` from the data; never edited.'
  || chr(10)
  || chr(10)
  || '| page | what it holds |'
  || chr(10)
  || '|---|---|'
  || chr(10)
  || coalesce(
    string_agg(
      '| `'
      || page
      || '` | '
      || replace(brief, '|', '\|')
      || ' |',
      chr(10)
      ORDER BY
        page
    ),
    ''
  )
  || chr(10) AS md
FROM
  composed_pages;
